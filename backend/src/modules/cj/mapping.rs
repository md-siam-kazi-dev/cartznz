//! Pure mapping between CJ Dropshipping API payloads and Cartznz
//! shapes. Everything here is DB-free and fixture-tested.
//!
//! CJ's exact payload shapes vary between API versions and cannot be
//! verified live without an API key, so extraction is deliberately
//! tolerant: fields are looked up under several known key spellings,
//! and string-or-number values are both accepted. Unknown or missing
//! optional data degrades to defaults; an item without an id or a
//! price is skipped rather than guessed.
//!
//! Money: CJ prices are USD decimal strings ("12.34"). They are
//! parsed to integer cents with exact string arithmetic — floats
//! never touch money. Selling price = cost + 50%, i.e.
//! `round(cost_cents * 1.5)` with half-up rounding, in integer math.

use std::collections::BTreeMap;

use mongodb::bson::{oid::ObjectId, DateTime};
use serde_json::Value;

use crate::{
    common::{
        errors::{AppError, AppResult},
        slug::slugify,
    },
    modules::products::{
        model::{Inventory, Product, ProductImage, ProductVariant, Rating, Seo, STATUS_DRAFT},
        validate::compute_in_stock,
    },
};

/// The store's CJ markup rule: selling price = CJ cost + 50%.
pub const MARKUP_NUMERATOR: i64 = 3;
pub const MARKUP_DENOMINATOR: i64 = 2;

/// Selling price in cents for a CJ cost in cents: cost × 1.5,
/// rounded half-up to the nearest cent, integer math only.
pub fn sell_price_cents(cost_cents: i64) -> i64 {
    if cost_cents <= 0 {
        return cost_cents.max(0);
    }
    (cost_cents * MARKUP_NUMERATOR + MARKUP_DENOMINATOR / 2) / MARKUP_DENOMINATOR
}

/// Parse a USD decimal string ("12", "12.3", "12.34", "$1,234.56")
/// into integer cents, exactly. A third decimal digit rounds half-up
/// ("12.345" → 1235). Returns `None` for anything that is not a
/// plain non-negative decimal.
pub fn parse_decimal_to_cents(raw: &str) -> Option<i64> {
    let cleaned: String = raw
        .trim()
        .trim_start_matches('$')
        .trim()
        .chars()
        .filter(|c| *c != ',')
        .collect();
    if cleaned.is_empty() || cleaned.starts_with('-') {
        return None;
    }
    let (whole, frac) = match cleaned.split_once('.') {
        Some((w, f)) => (w, f),
        None => (cleaned.as_str(), ""),
    };
    if whole.is_empty() || !whole.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if !frac.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let whole_cents: i64 = whole.parse::<i64>().ok()?.checked_mul(100)?;
    let frac_cents: i64 = match frac.len() {
        0 => 0,
        1 => frac.parse::<i64>().ok()? * 10,
        2 => frac.parse::<i64>().ok()?,
        _ => {
            let first_two: i64 = frac[..2].parse().ok()?;
            let third = frac.as_bytes()[2] - b'0';
            first_two + if third >= 5 { 1 } else { 0 }
        }
    };
    Some(whole_cents + frac_cents)
}

/// Price from a JSON value that may be a decimal string or a number.
pub fn price_value_to_cents(value: &Value) -> Option<i64> {
    match value {
        Value::String(s) => parse_decimal_to_cents(s),
        Value::Number(n) => parse_decimal_to_cents(&n.to_string()),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Flexible field extraction
// ---------------------------------------------------------------------------

fn as_flex_string(value: &Value) -> Option<String> {
    match value {
        Value::String(s) if !s.trim().is_empty() => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn get<'a>(obj: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    let map = obj.as_object()?;
    keys.iter().find_map(|k| map.get(*k))
}

/// First key whose value actually parses — a present-but-null (or
/// otherwise unusable) value must not shadow the fallback keys.
fn get_str(obj: &Value, keys: &[&str]) -> Option<String> {
    let map = obj.as_object()?;
    keys.iter()
        .find_map(|k| map.get(*k).and_then(as_flex_string))
}

fn get_cents(obj: &Value, keys: &[&str]) -> Option<i64> {
    let map = obj.as_object()?;
    keys.iter()
        .find_map(|k| map.get(*k).and_then(price_value_to_cents))
}

fn get_i64(obj: &Value, keys: &[&str]) -> Option<i64> {
    let map = obj.as_object()?;
    keys.iter().find_map(|k| {
        map.get(*k).and_then(|v| match v {
            Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)),
            Value::String(s) => s.trim().parse::<i64>().ok(),
            _ => None,
        })
    })
}

/// Collect the objects of a list that may live directly in `data`,
/// or under one of several wrapper keys.
fn list_entries<'a>(data: &'a Value, wrapper_keys: &[&str]) -> Vec<&'a Value> {
    if let Some(array) = data.as_array() {
        return array.iter().collect();
    }
    for key in wrapper_keys {
        if let Some(v) = data.get(key) {
            if let Some(array) = v.as_array() {
                return array.iter().collect();
            }
        }
    }
    Vec::new()
}

// ---------------------------------------------------------------------------
// Normalized CJ shapes (the only CJ data the rest of the app sees)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct CjSearchItem {
    pub cj_product_id: String,
    pub name: String,
    pub sku: String,
    pub image: Option<String>,
    pub cost_cents: i64,
    pub stock: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CjVariantDetail {
    pub cj_variant_id: String,
    pub sku: String,
    pub name: String,
    pub attributes: BTreeMap<String, String>,
    pub cost_cents: i64,
    pub stock: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CjProductDetail {
    pub cj_product_id: String,
    pub name: String,
    pub sku: String,
    pub description: String,
    pub images: Vec<String>,
    pub cost_cents: Option<i64>,
    pub stock: i64,
    pub variants: Vec<CjVariantDetail>,
}

/// Map a `GET /product/listV2` `data` payload to normalized items.
/// Shape: `data.content[].productList[]` (older shapes with a direct
/// `productList` are also accepted).
pub fn search_items(data: &Value) -> Vec<CjSearchItem> {
    let mut raw_items: Vec<&Value> = Vec::new();
    for page in list_entries(data, &["content"]) {
        raw_items.extend(list_entries(page, &["productList", "list"]));
    }
    if raw_items.is_empty() {
        raw_items = list_entries(data, &["productList", "list"]);
    }
    raw_items
        .into_iter()
        .filter_map(|item| {
            let cj_product_id = get_str(item, &["id", "pid", "productId"])?;
            let cost_cents = get_cents(item, &["nowPrice", "sellPrice", "price"])?;
            Some(CjSearchItem {
                cj_product_id,
                name: get_str(item, &["nameEn", "productNameEn", "name"])
                    .unwrap_or_else(|| "Untitled CJ product".to_string()),
                sku: get_str(item, &["sku", "productSku"]).unwrap_or_default(),
                image: get_str(item, &["bigImage", "image", "productImage"]),
                cost_cents,
                stock: get_i64(
                    item,
                    &["warehouseInventoryNum", "inventoryNum", "stock", "totalStock"],
                )
                .unwrap_or(0)
                .max(0),
            })
        })
        .collect()
}

/// Extract image URLs from the many shapes CJ uses: a plain URL
/// string, a JSON-encoded array string, an array of strings, or an
/// array of objects with an image field.
fn extract_images(value: Option<&Value>) -> Vec<String> {
    let Some(value) = value else {
        return Vec::new();
    };
    match value {
        Value::String(s) => {
            let trimmed = s.trim();
            if trimmed.starts_with('[') {
                if let Ok(parsed) = serde_json::from_str::<Value>(trimmed) {
                    return extract_images(Some(&parsed));
                }
                return Vec::new();
            }
            if trimmed.is_empty() {
                Vec::new()
            } else {
                vec![trimmed.to_string()]
            }
        }
        Value::Array(items) => items
            .iter()
            .flat_map(|item| match item {
                Value::String(_) => extract_images(Some(item)),
                Value::Object(_) => get_str(item, &["url", "imageUrl", "image", "src"])
                    .into_iter()
                    .collect(),
                _ => Vec::new(),
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Parse CJ's variant key ("Color:Red;Size:Large", "Color:Red-Size:L"
/// or a plain label like "Black") into attribute pairs. Anything that
/// is not a clean key:value list degrades to a single "Variant"
/// attribute holding the raw label.
fn parse_variant_attributes(variant_key: &str) -> BTreeMap<String, String> {
    let mut attributes = BTreeMap::new();
    for part in variant_key.split([';', '|']) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if let Some((k, v)) = part.split_once(':') {
            if !k.trim().is_empty() && !v.trim().is_empty() {
                attributes.insert(k.trim().to_string(), v.trim().to_string());
                continue;
            }
        }
        attributes.clear();
        attributes.insert("Variant".to_string(), variant_key.trim().to_string());
        return attributes;
    }
    if attributes.is_empty() {
        attributes.insert("Variant".to_string(), variant_key.trim().to_string());
    }
    attributes
}

/// Stock per CJ variant id from a stock payload, plus a
/// product-level total when CJ reports one without variant rows.
///
/// The preferred source is `GET /product/stock/getInventoryByPid`,
/// whose `data.variantInventories[]` carry per-warehouse rows per
/// variant; the legacy flat `list` shape (one row per variant) is
/// still accepted as a fallback.
pub fn stock_by_variant(data: &Value) -> (BTreeMap<String, i64>, Option<i64>) {
    if let Some(variant_inventories) =
        data.get("variantInventories").and_then(Value::as_array)
    {
        if !variant_inventories.is_empty() {
            let mut by_variant: BTreeMap<String, i64> = BTreeMap::new();
            for entry in variant_inventories {
                if let Some(vid) = get_str(entry, &["vid", "variantId", "id"]) {
                    let total: i64 =
                        variant_stock_rows(entry).iter().map(|r| r.total).sum();
                    *by_variant.entry(vid).or_insert(0) += total.max(0);
                }
            }
            let total = get_i64(data, &["totalInventoryNum", "totalStock", "inventoryNum"])
                .or_else(|| {
                    data.get("inventories").and_then(Value::as_array).map(|rows| {
                        rows.iter().map(|row| stock_row(row).total).sum::<i64>()
                    })
                });
            return (by_variant, total);
        }
    }
    let mut by_variant: BTreeMap<String, i64> = BTreeMap::new();
    let mut total = get_i64(data, &["totalInventoryNum", "totalStock", "inventoryNum"]);
    for entry in list_entries(data, &["list", "content", "stockList", "inventoryList"]) {
        let quantity = get_i64(
            entry,
            &["inventoryNum", "stock", "quantity", "totalInventoryNum"],
        )
        .unwrap_or(0)
        .max(0);
        match get_str(entry, &["vid", "variantId", "id"]) {
            Some(vid) => {
                *by_variant.entry(vid).or_insert(0) += quantity;
            }
            None => {
                total = Some(total.unwrap_or(0) + quantity);
            }
        }
    }
    (by_variant, total)
}

// ---------------------------------------------------------------------------
// Categories, warehouses and warehouse-level stock (Batch A)
// ---------------------------------------------------------------------------

/// One node of CJ's 3-level category tree (`GET /product/getCategory`).
/// Levels 1–2 do not always carry an id; level 3 always should.
#[derive(Debug, Clone, PartialEq)]
pub struct CjCategoryNode {
    pub id: Option<String>,
    pub name: String,
    pub children: Vec<CjCategoryNode>,
}

fn category_node(value: &Value, depth: usize) -> CjCategoryNode {
    let (name_keys, id_keys, child_keys): (&[&str], &[&str], &[&str]) = match depth {
        0 => (
            &["categoryFirstName", "nameEn", "name", "categoryName"],
            &["categoryFirstId", "categoryId", "id"],
            &[
                "categoryFirstList",
                "categorySecondList",
                "children",
                "secondList",
            ],
        ),
        1 => (
            &["categorySecondName", "nameEn", "name", "categoryName"],
            &["categorySecondId", "categoryId", "id"],
            &["categorySecondList", "categoryThirdList", "children", "thirdList"],
        ),
        _ => (&["categoryName", "nameEn", "name"], &["categoryId", "id"], &[]),
    };
    let children = if depth >= 2 {
        Vec::new()
    } else {
        child_keys
            .iter()
            .find_map(|key| value.get(key).and_then(Value::as_array))
            .map(|entries| {
                entries
                    .iter()
                    .map(|child| category_node(child, depth + 1))
                    .collect()
            })
            .unwrap_or_default()
    };
    CjCategoryNode {
        id: get_str(value, id_keys),
        name: get_str(value, name_keys)
            .unwrap_or_else(|| "Unnamed category".to_string()),
        children,
    }
}

/// Normalize a `GET /product/getCategory` `data` payload into the
/// 3-level tree.
pub fn category_tree(data: &Value) -> Vec<CjCategoryNode> {
    let entries: Vec<&Value> = if data.as_array().is_some() {
        list_entries(data, &[])
    } else {
        list_entries(data, &["list", "content", "categories", "categoryList"])
    };
    entries.iter().map(|entry| category_node(entry, 0)).collect()
}

/// One CJ warehouse (`GET /product/globalWarehouseList`).
#[derive(Debug, Clone, PartialEq)]
pub struct CjWarehouse {
    pub id: Option<String>,
    pub name: String,
    pub area_id: Option<String>,
    pub area_en: Option<String>,
    pub country_code: Option<String>,
    pub disabled: bool,
}

/// Normalize a `GET /product/globalWarehouseList` `data` payload.
pub fn warehouses(data: &Value) -> Vec<CjWarehouse> {
    let entries: Vec<&Value> = if data.as_array().is_some() {
        list_entries(data, &[])
    } else {
        list_entries(data, &["list", "content", "warehouses"])
    };
    entries
        .into_iter()
        .filter_map(|entry| {
            let name = get_str(entry, &["nameEn", "name", "areaEn"])?;
            let disabled = matches!(entry.get("disabled"), Some(Value::Bool(true)))
                || get_i64(entry, &["disabled"]) == Some(1);
            Some(CjWarehouse {
                id: get_str(entry, &["id", "warehouseId", "storageId"]),
                name,
                area_id: get_str(entry, &["areaId"]),
                area_en: get_str(entry, &["areaEn"]),
                country_code: get_str(entry, &["countryCode"]),
                disabled,
            })
        })
        .collect()
}

/// Stock in one warehouse for one variant. CJ's deprecated
/// `storageNum` field is deliberately never read.
#[derive(Debug, Clone, PartialEq)]
pub struct CjStockRow {
    pub warehouse_name: Option<String>,
    pub country_code: Option<String>,
    pub total: i64,
    pub cj_inventory: i64,
    pub factory_inventory: i64,
    pub verified: Option<bool>,
}

fn stock_row(value: &Value) -> CjStockRow {
    let verified = match value.get("verifiedWarehouse") {
        Some(Value::Bool(b)) => Some(*b),
        Some(Value::Number(n)) => n.as_i64().map(|n| n != 0),
        _ => None,
    };
    CjStockRow {
        warehouse_name: get_str(
            value,
            &["areaEn", "warehouseName", "nameEn", "storageName", "name"],
        ),
        country_code: get_str(value, &["countryCode"]),
        total: get_i64(
            value,
            &[
                "totalInventory",
                "totalInventoryNum",
                "inventoryNum",
                "stock",
                "quantity",
            ],
        )
        .unwrap_or(0)
        .max(0),
        cj_inventory: get_i64(value, &["cjInventory", "cjInventoryNum"])
            .unwrap_or(0)
            .max(0),
        factory_inventory: get_i64(value, &["factoryInventory", "factoryInventoryNum"])
            .unwrap_or(0)
            .max(0),
        verified,
    }
}

/// The per-warehouse rows inside one `variantInventories[]` entry
/// (or the entry itself when CJ reports a single aggregate row).
fn variant_stock_rows(entry: &Value) -> Vec<CjStockRow> {
    for key in ["inventory", "inventories", "stock"] {
        if let Some(rows) = entry.get(key).and_then(Value::as_array) {
            if !rows.is_empty() {
                return rows.iter().map(stock_row).collect();
            }
        }
    }
    vec![stock_row(entry)]
}

/// Stock for one CJ variant, broken down by warehouse.
#[derive(Debug, Clone, PartialEq)]
pub struct CjVariantStock {
    pub cj_variant_id: String,
    /// Sum of the per-warehouse totals.
    pub total: i64,
    pub rows: Vec<CjStockRow>,
}

/// Stock for one CJ product (`GET /product/stock/getInventoryByPid`):
/// per-variant rows plus the product-level warehouse rows.
#[derive(Debug, Clone, PartialEq)]
pub struct CjProductStock {
    pub cj_product_id: String,
    /// Sum over all variants (or over the product-level rows when CJ
    /// reports no variant breakdown).
    pub total: i64,
    pub variants: Vec<CjVariantStock>,
    pub warehouse_rows: Vec<CjStockRow>,
}

/// Normalize a `GET /product/stock/getInventoryByPid` `data` payload.
pub fn inventory_by_pid(data: &Value, cj_product_id: &str) -> CjProductStock {
    let mut variants = Vec::new();
    if let Some(entries) = data.get("variantInventories").and_then(Value::as_array) {
        for entry in entries {
            if let Some(vid) = get_str(entry, &["vid", "variantId", "id"]) {
                let rows = variant_stock_rows(entry);
                let total = rows.iter().map(|r| r.total).sum::<i64>().max(0);
                variants.push(CjVariantStock {
                    cj_variant_id: vid,
                    total,
                    rows,
                });
            }
        }
    }
    let warehouse_rows: Vec<CjStockRow> = data
        .get("inventories")
        .and_then(Value::as_array)
        .map(|rows| rows.iter().map(stock_row).collect())
        .unwrap_or_default();
    let total = if variants.is_empty() {
        warehouse_rows.iter().map(|r| r.total).sum::<i64>()
    } else {
        variants.iter().map(|v| v.total).sum::<i64>()
    };
    CjProductStock {
        cj_product_id: cj_product_id.to_string(),
        total: total.max(0),
        variants,
        warehouse_rows,
    }
}

/// Normalize a `GET /product/stock/queryByVid` or
/// `GET /product/stock/queryBySku` payload: an array of per-warehouse
/// rows for a single variant.
pub fn variant_stock(data: &Value, cj_variant_id: &str) -> CjVariantStock {
    let entries: Vec<&Value> = if data.as_array().is_some() {
        list_entries(data, &[])
    } else {
        list_entries(data, &["list", "content", "inventories", "stockList"])
    };
    let rows: Vec<CjStockRow> = entries.iter().map(|entry| stock_row(entry)).collect();
    let total = rows.iter().map(|r| r.total).sum::<i64>().max(0);
    let cj_variant_id = if cj_variant_id.is_empty() {
        entries
            .first()
            .and_then(|entry| get_str(entry, &["vid", "variantId", "id"]))
            .unwrap_or_default()
    } else {
        cj_variant_id.to_string()
    };
    CjVariantStock {
        cj_variant_id,
        total,
        rows,
    }
}

/// Map the CJ product detail payload (plus the optional variants and
/// stock payloads) into the normalized detail shape.
pub fn product_detail(
    detail: &Value,
    variants_data: Option<&Value>,
    stock_data: Option<&Value>,
) -> AppResult<CjProductDetail> {
    let cj_product_id = get_str(detail, &["pid", "id", "productId"])
        .ok_or_else(|| AppError::ServiceUnavailable("CJ returned a product without an id".into()))?;
    let name = get_str(detail, &["productNameEn", "nameEn", "name"])
        .ok_or_else(|| AppError::ServiceUnavailable("CJ returned a product without a name".into()))?;

    let mut images = extract_images(get(
        detail,
        &["productImage", "productImages", "imageList", "images"],
    ));
    if images.is_empty() {
        images = extract_images(get(detail, &["bigImage", "image"]));
    }

    let (stock_map, stock_total) = match stock_data {
        Some(data) => stock_by_variant(data),
        None => (BTreeMap::new(), None),
    };

    let mut variants: Vec<CjVariantDetail> = Vec::new();
    let variant_entries: Vec<&Value> = match variants_data {
        Some(data) => list_entries(data, &["list", "content", "variants", "variantList"]),
        None => list_entries(detail, &["variants", "variantList", "productVariants"]),
    };
    for entry in variant_entries {
        let Some(cj_variant_id) = get_str(entry, &["vid", "id", "variantId"]) else {
            continue;
        };
        let Some(cost_cents) =
            get_cents(entry, &["variantSellPrice", "sellPrice", "nowPrice", "price"])
        else {
            continue;
        };
        let variant_key = get_str(entry, &["variantKey", "variantName", "name"])
            .unwrap_or_else(|| "Default".to_string());
        let stock = stock_map
            .get(&cj_variant_id)
            .copied()
            .or_else(|| {
                get_i64(
                    entry,
                    &["variantInventoryNum", "inventoryNum", "stock", "quantity"],
                )
            })
            .unwrap_or(0)
            .max(0);
        variants.push(CjVariantDetail {
            cj_variant_id,
            sku: get_str(entry, &["variantSku", "sku"]).unwrap_or_default(),
            name: variant_key.clone(),
            attributes: parse_variant_attributes(&variant_key),
            cost_cents,
            stock,
        });
    }

    let stock = if !variants.is_empty() {
        variants.iter().map(|v| v.stock).sum()
    } else {
        stock_total
            .or_else(|| get_i64(detail, &["warehouseInventoryNum", "inventoryNum", "stock"]))
            .unwrap_or(0)
            .max(0)
    };

    Ok(CjProductDetail {
        cj_product_id,
        name,
        sku: get_str(detail, &["sku", "productSku"]).unwrap_or_default(),
        description: get_str(detail, &["description", "productDescription", "desc"])
            .unwrap_or_default(),
        images,
        cost_cents: get_cents(detail, &["sellPrice", "nowPrice", "price"]),
        stock,
        variants,
    })
}

// ---------------------------------------------------------------------------
// Cartznz product mapping
// ---------------------------------------------------------------------------

fn inventory(quantity: i64) -> Inventory {
    Inventory {
        quantity: quantity.max(0),
        reserved: 0,
        track_inventory: true,
        low_stock_threshold: 0,
    }
}

/// Build the Cartznz product document for an import: status `draft`,
/// prices at CJ cost + 50%, CJ linkage fields stored. Slug/SKU
/// uniqueness and validation are the service layer's job
/// (ProductService::create_imported).
pub fn build_product(detail: &CjProductDetail, category_id: ObjectId, now: DateTime) -> Product {
    let variants: Vec<ProductVariant> = detail
        .variants
        .iter()
        .map(|v| ProductVariant {
            id: ObjectId::new(),
            sku: v.sku.clone(),
            name: v.name.clone(),
            attributes: v.attributes.clone(),
            price: sell_price_cents(v.cost_cents),
            compare_at_price: None,
            inventory: inventory(v.stock),
            is_active: true,
            cj_variant_id: Some(v.cj_variant_id.clone()),
            cj_cost_cents: Some(v.cost_cents),
        })
        .collect();
    let has_variants = !variants.is_empty();
    let (price, cj_cost_cents) = if has_variants {
        let min_price = variants.iter().map(|v| v.price).min().unwrap_or(0);
        let cost = detail.cost_cents.or_else(|| {
            detail.variants.iter().map(|v| v.cost_cents).min()
        });
        (min_price, cost)
    } else {
        let cost = detail.cost_cents.unwrap_or(0);
        (sell_price_cents(cost), Some(cost))
    };
    let sku = if detail.sku.trim().is_empty() {
        format!("CJ-{}", detail.cj_product_id)
    } else {
        detail.sku.clone()
    };
    Product {
        id: None,
        name: detail.name.clone(),
        slug: slugify(&detail.name),
        description: detail.description.clone(),
        short_description: String::new(),
        category_id,
        sku,
        images: detail
            .images
            .iter()
            .enumerate()
            .map(|(i, url)| ProductImage {
                url: url.clone(),
                alt: detail.name.clone(),
                is_primary: i == 0,
                sort_order: i as i32,
            })
            .collect(),
        price,
        compare_at_price: None,
        currency: "USD".to_string(),
        has_variants,
        variants,
        inventory: if has_variants {
            Inventory::default()
        } else {
            inventory(detail.stock)
        },
        attributes: BTreeMap::new(),
        tags: vec!["cj-dropshipping".to_string()],
        status: STATUS_DRAFT.to_string(),
        is_featured: false,
        seo: Seo::default(),
        rating: Rating::default(),
        in_stock: false, // recomputed by the service on insert
        cj_product_id: Some(detail.cj_product_id.clone()),
        cj_cost_cents,
        cj_last_synced_at: Some(now),
        cj_auto_price: true,
        created_at: now,
        updated_at: now,
    }
}

/// Apply a fresh CJ detail to an imported product during sync:
/// variant inventory follows CJ stock (never below the reserved
/// amount), costs are refreshed, and prices are rewritten from cost
/// at +50% only when the product's `cj_auto_price` is on. CJ variants
/// that no longer exist keep their last-known values — sync never
/// deletes anything.
pub fn apply_sync(product: &mut Product, detail: &CjProductDetail, now: DateTime) {
    if product.has_variants {
        for variant in &mut product.variants {
            let Some(cj_variant_id) = variant.cj_variant_id.clone() else {
                continue;
            };
            if let Some(fresh) = detail
                .variants
                .iter()
                .find(|v| v.cj_variant_id == cj_variant_id)
            {
                variant.cj_cost_cents = Some(fresh.cost_cents);
                if product.cj_auto_price {
                    variant.price = sell_price_cents(fresh.cost_cents);
                }
                variant.inventory.quantity =
                    fresh.stock.max(variant.inventory.reserved).max(0);
            }
        }
        if let Some(min_price) = product
            .variants
            .iter()
            .filter(|v| v.is_active)
            .map(|v| v.price)
            .min()
        {
            product.price = min_price;
        }
        product.cj_cost_cents = detail
            .cost_cents
            .or_else(|| detail.variants.iter().map(|v| v.cost_cents).min())
            .or(product.cj_cost_cents);
    } else {
        product.inventory.quantity = detail.stock.max(product.inventory.reserved).max(0);
        if let Some(cost) = detail.cost_cents {
            product.cj_cost_cents = Some(cost);
            if product.cj_auto_price {
                product.price = sell_price_cents(cost);
            }
        }
    }
    product.cj_last_synced_at = Some(now);
    product.updated_at = now;
    product.in_stock = compute_in_stock(product);
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEARCH_FIXTURE: &str = r#"{
        "content": [
            {
                "pageNumber": 1,
                "totalRecords": 2,
                "productList": [
                    {
                        "id": "240101010101010101",
                        "nameEn": "Winter Kids Balaclava",
                        "sku": "CJYD123456",
                        "bigImage": "https://oss-cf.cjdropshipping.com/product/1.jpg",
                        "sellPrice": "8.40",
                        "nowPrice": "6.20",
                        "categoryId": "123",
                        "warehouseInventoryNum": 1523
                    },
                    {
                        "id": "240202020202020202",
                        "nameEn": "LED Desk Lamp",
                        "sku": "CJYD654321",
                        "bigImage": "https://oss-cf.cjdropshipping.com/product/2.jpg",
                        "sellPrice": 12.34,
                        "nowPrice": null,
                        "warehouseInventoryNum": 0
                    },
                    { "nameEn": "No id, skipped", "sellPrice": "1.00" },
                    { "id": "x", "nameEn": "No price, skipped" }
                ]
            }
        ]
    }"#;

    const DETAIL_FIXTURE: &str = r#"{
        "pid": "240101010101010101",
        "productNameEn": "Winter Kids Balaclava",
        "sku": "CJYD123456",
        "description": "<p>Warm fleece balaclava for kids.</p>",
        "productImage": "[\"https://oss-cf.cjdropshipping.com/product/1.jpg\", \"https://oss-cf.cjdropshipping.com/product/1b.jpg\"]",
        "sellPrice": "6.20",
        "warehouseInventoryNum": 3000
    }"#;

    const VARIANTS_FIXTURE: &str = r#"{
        "list": [
            {
                "vid": "240101010101010111",
                "variantSku": "CJYD123456-WHT",
                "variantKey": "Color:White",
                "variantSellPrice": "6.20",
                "variantInventoryNum": 800
            },
            {
                "vid": "240101010101010222",
                "variantSku": "CJYD123456-PNK",
                "variantKey": "Color:Pink",
                "variantSellPrice": "6.50",
                "variantInventoryNum": 700
            }
        ]
    }"#;

    const STOCK_FIXTURE: &str = r#"{
        "list": [
            { "vid": "240101010101010111", "inventoryNum": 812 },
            { "vid": "240101010101010222", "inventoryNum": 690 }
        ]
    }"#;

    #[test]
    fn decimal_parsing_is_exact() {
        assert_eq!(parse_decimal_to_cents("10.00"), Some(1000));
        assert_eq!(parse_decimal_to_cents("12.34"), Some(1234));
        assert_eq!(parse_decimal_to_cents("0.01"), Some(1));
        assert_eq!(parse_decimal_to_cents("7"), Some(700));
        assert_eq!(parse_decimal_to_cents("7.5"), Some(750));
        assert_eq!(parse_decimal_to_cents("$1,234.56"), Some(123456));
        assert_eq!(parse_decimal_to_cents(" 12.34 "), Some(1234));
        // Third decimal rounds half-up.
        assert_eq!(parse_decimal_to_cents("12.345"), Some(1235));
        assert_eq!(parse_decimal_to_cents("12.344"), Some(1234));
        // Rejections.
        assert_eq!(parse_decimal_to_cents(""), None);
        assert_eq!(parse_decimal_to_cents("abc"), None);
        assert_eq!(parse_decimal_to_cents("-1.00"), None);
        assert_eq!(parse_decimal_to_cents("1.2.3"), None);
        assert_eq!(parse_decimal_to_cents("12."), Some(1200));
    }

    #[test]
    fn markup_is_cost_plus_fifty_percent() {
        assert_eq!(sell_price_cents(1000), 1500); // $10.00 → $15.00
        assert_eq!(sell_price_cents(1234), 1851); // $12.34 → $18.51
        assert_eq!(sell_price_cents(620), 930);
        assert_eq!(sell_price_cents(1), 2); // 1.5 rounds half-up
        assert_eq!(sell_price_cents(999), 1499); // 1498.5 → 1499
        assert_eq!(sell_price_cents(0), 0);
    }

    #[test]
    fn search_fixture_maps_to_normalized_items() {
        let data: Value = serde_json::from_str(SEARCH_FIXTURE).unwrap();
        let items = search_items(&data);
        assert_eq!(items.len(), 2, "items without id or price are skipped");
        assert_eq!(items[0].cj_product_id, "240101010101010101");
        assert_eq!(items[0].name, "Winter Kids Balaclava");
        assert_eq!(items[0].cost_cents, 620, "nowPrice wins over sellPrice");
        assert_eq!(items[0].stock, 1523);
        assert_eq!(items[1].cost_cents, 1234, "numeric sellPrice parses exactly");
        assert_eq!(items[1].stock, 0);
    }

    #[test]
    fn detail_fixture_merges_variants_and_stock() {
        let detail: Value = serde_json::from_str(DETAIL_FIXTURE).unwrap();
        let variants: Value = serde_json::from_str(VARIANTS_FIXTURE).unwrap();
        let stock: Value = serde_json::from_str(STOCK_FIXTURE).unwrap();
        let mapped = product_detail(&detail, Some(&variants), Some(&stock)).unwrap();
        assert_eq!(mapped.name, "Winter Kids Balaclava");
        assert_eq!(mapped.images.len(), 2, "JSON-string image array is decoded");
        assert_eq!(mapped.cost_cents, Some(620));
        assert_eq!(mapped.variants.len(), 2);
        assert_eq!(mapped.variants[0].cost_cents, 620);
        assert_eq!(
            mapped.variants[0].stock, 812,
            "stock endpoint overrides the variant payload's own stock"
        );
        assert_eq!(mapped.variants[0].attributes.get("Color").unwrap(), "White");
        assert_eq!(mapped.stock, 812 + 690);
    }

    #[test]
    fn build_product_applies_markup_and_draft_status() {
        let detail: Value = serde_json::from_str(DETAIL_FIXTURE).unwrap();
        let variants: Value = serde_json::from_str(VARIANTS_FIXTURE).unwrap();
        let mapped = product_detail(&detail, Some(&variants), None).unwrap();
        let now = DateTime::now();
        let product = build_product(&mapped, ObjectId::new(), now);
        assert_eq!(product.status, STATUS_DRAFT);
        assert_eq!(product.cj_product_id.as_deref(), Some("240101010101010101"));
        assert_eq!(product.variants.len(), 2);
        assert_eq!(product.variants[0].price, 930, "620 cost + 50%");
        assert_eq!(product.variants[1].price, 975, "650 cost + 50%");
        assert_eq!(product.price, 930, "product price is the cheapest variant");
        assert_eq!(product.variants[0].inventory.quantity, 800);
        assert_eq!(
            product.variants[0].cj_variant_id.as_deref(),
            Some("240101010101010111")
        );
        assert!(product.cj_auto_price);
        assert!(product.cj_last_synced_at.is_some());
    }

    #[test]
    fn apply_sync_refreshes_stock_and_prices_only_when_auto_price() {
        let detail: Value = serde_json::from_str(DETAIL_FIXTURE).unwrap();
        let variants: Value = serde_json::from_str(VARIANTS_FIXTURE).unwrap();
        let mapped = product_detail(&detail, Some(&variants), None).unwrap();
        let now = DateTime::now();
        let mut product = build_product(&mapped, ObjectId::new(), now);

        // CJ raises the White variant's cost to $8.00 and stock drops.
        let mut changed = mapped.clone();
        changed.variants[0].cost_cents = 800;
        changed.variants[0].stock = 5;
        apply_sync(&mut product, &changed, now);
        assert_eq!(product.variants[0].price, 1200, "800 + 50%");
        assert_eq!(product.variants[0].inventory.quantity, 5);
        assert_eq!(product.variants[0].cj_cost_cents, Some(800));

        // With auto-price off, prices freeze but stock still syncs.
        product.cj_auto_price = false;
        changed.variants[0].cost_cents = 900;
        changed.variants[0].stock = 3;
        apply_sync(&mut product, &changed, now);
        assert_eq!(product.variants[0].price, 1200, "price frozen");
        assert_eq!(product.variants[0].inventory.quantity, 3);
        assert_eq!(product.variants[0].cj_cost_cents, Some(900));
    }

    const CATEGORY_FIXTURE: &str = r#"[
        {
            "categoryFirstName": "Women's Clothing",
            "categoryFirstList": [
                {
                    "categorySecondName": "Dresses",
                    "categorySecondList": [
                        { "categoryId": "30101", "categoryName": "Midi Dresses" },
                        { "categoryId": "30102", "categoryName": "Maxi Dresses" }
                    ]
                },
                {
                    "categorySecondName": "Tops",
                    "categorySecondList": [
                        { "categoryId": "30201", "categoryName": "Blouses" }
                    ]
                }
            ]
        },
        {
            "categoryFirstName": "Electronics",
            "categoryFirstList": [
                {
                    "categorySecondName": "Audio",
                    "categorySecondList": [
                        { "categoryId": "10101", "categoryName": "Headphones" }
                    ]
                }
            ]
        }
    ]"#;

    const WAREHOUSE_FIXTURE: &str = r#"[
        {
            "id": "wh-cn-1",
            "areaId": "1",
            "areaEn": "China Warehouse",
            "countryCode": "CN",
            "nameEn": "Shenzhen",
            "disabled": false
        },
        {
            "id": "wh-us-1",
            "areaId": "2",
            "areaEn": "US Warehouse",
            "countryCode": "US",
            "nameEn": "New Jersey",
            "disabled": true
        },
        { "areaEn": "No nameEn value, skipped via name fallback" }
    ]"#;

    const INVENTORY_BY_PID_FIXTURE: &str = r#"{
        "inventories": [
            { "areaEn": "China Warehouse", "countryCode": "CN", "totalInventory": 1600, "cjInventory": 1200, "factoryInventory": 400, "verifiedWarehouse": true },
            { "areaEn": "US Warehouse", "countryCode": "US", "totalInventory": 60, "cjInventory": 60, "factoryInventory": 0, "verifiedWarehouse": false }
        ],
        "variantInventories": [
            {
                "vid": "VID-WHT",
                "inventory": [
                    { "areaEn": "China Warehouse", "countryCode": "CN", "totalInventory": 800, "cjInventory": 600, "factoryInventory": 200, "verifiedWarehouse": true, "storageNum": 9999 },
                    { "areaEn": "US Warehouse", "countryCode": "US", "totalInventory": 50, "cjInventory": 50, "factoryInventory": 0 }
                ]
            },
            {
                "vid": "VID-PNK",
                "inventory": [
                    { "areaEn": "China Warehouse", "countryCode": "CN", "totalInventory": 800, "cjInventory": 600, "factoryInventory": 200 },
                    { "areaEn": "US Warehouse", "countryCode": "US", "totalInventory": 10, "cjInventory": 10, "factoryInventory": 0 }
                ]
            }
        ]
    }"#;

    const STOCK_BY_VID_FIXTURE: &str = r#"[
        { "vid": "VID-WHT", "areaEn": "China Warehouse", "countryCode": "CN", "totalInventoryNum": 812, "cjInventoryNum": 700, "factoryInventoryNum": 112, "storageNum": 4242 },
        { "vid": "VID-WHT", "areaEn": "US Warehouse", "countryCode": "US", "totalInventoryNum": 40, "cjInventoryNum": 40, "factoryInventoryNum": 0 }
    ]"#;

    #[test]
    fn category_fixture_normalizes_the_three_level_tree() {
        let data: Value = serde_json::from_str(CATEGORY_FIXTURE).unwrap();
        let tree = category_tree(&data);
        assert_eq!(tree.len(), 2);
        let clothing = &tree[0];
        assert_eq!(clothing.name, "Women's Clothing");
        assert_eq!(clothing.children.len(), 2);
        let dresses = &clothing.children[0];
        assert_eq!(dresses.name, "Dresses");
        assert_eq!(dresses.children.len(), 2);
        assert_eq!(dresses.children[0].name, "Midi Dresses");
        assert_eq!(dresses.children[0].id.as_deref(), Some("30101"));
        assert!(dresses.children[0].children.is_empty());
        assert_eq!(tree[1].children[0].children[0].id.as_deref(), Some("10101"));
    }

    #[test]
    fn warehouse_fixture_parses_names_countries_and_disabled() {
        let data: Value = serde_json::from_str(WAREHOUSE_FIXTURE).unwrap();
        let list = warehouses(&data);
        assert_eq!(list.len(), 3, "every row with a usable name is kept");
        assert_eq!(list[0].name, "Shenzhen");
        assert_eq!(list[0].area_en.as_deref(), Some("China Warehouse"));
        assert_eq!(list[0].country_code.as_deref(), Some("CN"));
        assert!(!list[0].disabled);
        assert!(list[1].disabled);
        // The third row falls back to areaEn for its name.
        assert_eq!(list[2].name, "No nameEn value, skipped via name fallback");
    }

    #[test]
    fn inventory_by_pid_sums_variant_totals_across_warehouses() {
        let data: Value = serde_json::from_str(INVENTORY_BY_PID_FIXTURE).unwrap();
        let stock = inventory_by_pid(&data, "PID-1");
        assert_eq!(stock.cj_product_id, "PID-1");
        assert_eq!(stock.variants.len(), 2);
        assert_eq!(stock.variants[0].cj_variant_id, "VID-WHT");
        assert_eq!(
            stock.variants[0].total, 850,
            "800 CN + 50 US; the deprecated storageNum is ignored"
        );
        assert_eq!(stock.variants[0].rows[0].cj_inventory, 600);
        assert_eq!(stock.variants[0].rows[0].factory_inventory, 200);
        assert_eq!(stock.variants[0].rows[0].verified, Some(true));
        assert_eq!(stock.variants[1].total, 810);
        assert_eq!(stock.total, 850 + 810);
        assert_eq!(stock.warehouse_rows.len(), 2);
        assert_eq!(stock.warehouse_rows[0].total, 1600);

        // The same payload drives sync's stock map identically.
        let (by_variant, _) = stock_by_variant(&data);
        assert_eq!(by_variant.get("VID-WHT"), Some(&850));
        assert_eq!(by_variant.get("VID-PNK"), Some(&810));
    }

    #[test]
    fn stock_by_vid_fixture_parses_per_warehouse_rows() {
        let data: Value = serde_json::from_str(STOCK_BY_VID_FIXTURE).unwrap();
        let stock = variant_stock(&data, "VID-WHT");
        assert_eq!(stock.cj_variant_id, "VID-WHT");
        assert_eq!(stock.rows.len(), 2);
        assert_eq!(
            stock.total, 852,
            "totalInventoryNum wins; storageNum (4242) is deprecated and ignored"
        );
        assert_eq!(stock.rows[0].cj_inventory, 700);
        assert_eq!(stock.rows[0].factory_inventory, 112);
        assert_eq!(stock.rows[1].warehouse_name.as_deref(), Some("US Warehouse"));
    }

    #[test]
    fn legacy_product_doc_without_cj_fields_still_deserializes() {
        // The 6 seeded demo products predate the CJ fields: serde
        // defaults must fill them in.
        use mongodb::bson::doc;
        let legacy = doc! {
            "_id": ObjectId::parse_str("64b64c2f4f9b1a2c3d4e5f60").unwrap(),
            "name": "Aurora Headphones",
            "slug": "aurora-headphones",
            "categoryId": ObjectId::parse_str("64b64c2f4f9b1a2c3d4e5f61").unwrap(),
            "sku": "AUR-1",
            "price": 12999_i64,
            "createdAt": DateTime::from_millis(0),
            "updatedAt": DateTime::from_millis(0),
        };
        let product: Product =
            mongodb::bson::from_document(legacy).expect("legacy product deserializes");
        assert_eq!(product.name, "Aurora Headphones");
        assert!(product.cj_product_id.is_none());
        assert!(product.cj_cost_cents.is_none());
        assert!(product.cj_last_synced_at.is_none());
        assert!(product.cj_auto_price);
        assert!(product.variants.iter().all(|v| v.cj_variant_id.is_none()));
    }
}

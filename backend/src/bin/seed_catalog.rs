//! Seed a small development catalog.
//!
//! Usage:
//!   cargo run --bin seed_catalog
//!
//! DEV ONLY. Inserts sample categories and products **only when the
//! products collection is empty** — it is a no-op on any database that
//! already has products, so it cannot overwrite real catalog data.
//! Prices are integer USD cents. Images are placeholder URLs.

use std::collections::BTreeMap;

use anyhow::Context;

use cartznz_backend::{
    config::AppConfig,
    database,
    modules::{
        categories::{dto::CreateCategoryRequest, service::CategoryService},
        products::{
            dto::{CreateProductRequest, ProductImageInput, VariantInput},
            model::Inventory,
            service::ProductService,
        },
    },
};

fn image(text: &str) -> ProductImageInput {
    ProductImageInput {
        url: format!("https://placehold.co/600x600/171717/ffffff/png?text={text}"),
        alt: text.replace('+', " "),
        is_primary: true,
        sort_order: 0,
    }
}

fn inventory(quantity: i64, low_stock_threshold: i64) -> Inventory {
    Inventory {
        quantity,
        reserved: 0,
        track_inventory: true,
        low_stock_threshold,
    }
}

fn variant(
    sku: &str,
    name: &str,
    attributes: &[(&str, &str)],
    price: i64,
    compare: Option<i64>,
    quantity: i64,
) -> VariantInput {
    VariantInput {
        id: None,
        sku: sku.to_string(),
        name: name.to_string(),
        attributes: attributes
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
        price,
        compare_at_price: compare,
        inventory: inventory(quantity, 3),
        is_active: true,
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = AppConfig::from_env().context("invalid configuration")?;
    let db = database::connect(&config).await?;
    database::ping(&db).await.context("MongoDB is not reachable")?;
    database::init_indexes(&db).await?;

    let products = ProductService::new(&db);
    if products.repository().count_all().await? > 0 {
        println!("products collection is not empty; nothing to seed");
        return Ok(());
    }

    let categories = CategoryService::new(&db);
    let mk_category = |name: &str, parent_id: Option<String>, sort_order: i32| CreateCategoryRequest {
        name: name.to_string(),
        slug: None,
        description: Some(format!("{name} products")),
        image: None,
        parent_id,
        is_active: Some(true),
        sort_order: Some(sort_order),
    };

    let electronics = categories.create(mk_category("Electronics", None, 1)).await?;
    let fashion = categories.create(mk_category("Fashion", None, 2)).await?;
    let home = categories.create(mk_category("Home & Living", None, 3)).await?;
    let smartphones = categories
        .create(mk_category("Smartphones", Some(electronics.id.clone()), 1))
        .await?;
    let laptops = categories
        .create(mk_category("Laptops", Some(electronics.id.clone()), 2))
        .await?;

    let mut attrs = BTreeMap::new();
    attrs.insert("brand".to_string(), "Aurora".to_string());
    attrs.insert("connectivity".to_string(), "Bluetooth 5.3".to_string());

    let catalog: Vec<CreateProductRequest> = vec![
        CreateProductRequest {
            name: "Aurora Wireless Headphones".into(),
            slug: None,
            description: "Over-ear wireless headphones with active noise cancellation and 40 hours of battery life.".into(),
            short_description: "Noise-cancelling over-ear headphones".into(),
            category_id: electronics.id.clone(),
            sku: "CART-HEAD-001".into(),
            images: vec![image("Headphones")],
            price: 12999,
            compare_at_price: Some(17999),
            variants: vec![],
            inventory: inventory(40, 5),
            attributes: attrs.clone(),
            tags: vec!["headphones".into(), "wireless".into(), "audio".into()],
            status: Some("active".into()),
            is_featured: true,
            seo: Default::default(),
        },
        CreateProductRequest {
            name: "Nebula Smartphone X2".into(),
            slug: None,
            description: "6.5-inch OLED display, 5G, and an all-day battery. Choose your storage size.".into(),
            short_description: "5G smartphone with OLED display".into(),
            category_id: smartphones.id.clone(),
            sku: "CART-PHONE-001".into(),
            images: vec![image("Smartphone")],
            price: 69900,
            compare_at_price: None,
            variants: vec![
                variant("CART-PHONE-001-128", "128 GB", &[("storage", "128 GB")], 69900, None, 25),
                variant("CART-PHONE-001-256", "256 GB", &[("storage", "256 GB")], 79900, None, 15),
            ],
            inventory: Inventory::default(),
            attributes: BTreeMap::new(),
            tags: vec!["smartphone".into(), "5g".into()],
            status: Some("active".into()),
            is_featured: true,
            seo: Default::default(),
        },
        CreateProductRequest {
            name: "UltraSlim Laptop 14".into(),
            slug: None,
            description: "A 14-inch aluminium laptop with 16 GB RAM and a 512 GB SSD, weighing just 1.2 kg.".into(),
            short_description: "Lightweight 14-inch laptop".into(),
            category_id: laptops.id.clone(),
            sku: "CART-LAP-001".into(),
            images: vec![image("Laptop")],
            price: 119900,
            compare_at_price: Some(139900),
            variants: vec![],
            inventory: inventory(12, 3),
            attributes: BTreeMap::new(),
            tags: vec!["laptop".into(), "ultrabook".into()],
            status: Some("active".into()),
            is_featured: false,
            seo: Default::default(),
        },
        CreateProductRequest {
            name: "Classic Cotton T-Shirt".into(),
            slug: None,
            description: "A heavyweight 100% cotton tee with a regular fit. Pick your size.".into(),
            short_description: "100% cotton t-shirt".into(),
            category_id: fashion.id.clone(),
            sku: "CART-TEE-001".into(),
            images: vec![image("T-Shirt")],
            price: 2499,
            compare_at_price: Some(3499),
            variants: vec![
                variant("CART-TEE-001-S", "S", &[("size", "S")], 2499, Some(3499), 30),
                variant("CART-TEE-001-M", "M", &[("size", "M")], 2499, Some(3499), 45),
                variant("CART-TEE-001-L", "L", &[("size", "L")], 2499, Some(3499), 20),
            ],
            inventory: Inventory::default(),
            attributes: BTreeMap::new(),
            tags: vec!["t-shirt".into(), "cotton".into(), "clothing".into()],
            status: Some("active".into()),
            is_featured: true,
            seo: Default::default(),
        },
        CreateProductRequest {
            name: "Ceramic Pour-Over Coffee Set".into(),
            slug: None,
            description: "Hand-glazed ceramic dripper and carafe set for two cups of pour-over coffee.".into(),
            short_description: "Ceramic pour-over set".into(),
            category_id: home.id.clone(),
            sku: "CART-COF-001".into(),
            images: vec![image("Coffee+Set")],
            price: 4999,
            compare_at_price: None,
            variants: vec![],
            inventory: inventory(25, 5),
            attributes: BTreeMap::new(),
            tags: vec!["coffee".into(), "kitchen".into(), "ceramic".into()],
            status: Some("active".into()),
            is_featured: false,
            seo: Default::default(),
        },
        CreateProductRequest {
            name: "Ergonomic Desk Lamp".into(),
            slug: None,
            description: "Dimmable LED desk lamp with adjustable arm and warm-to-cool colour temperature.".into(),
            short_description: "Dimmable LED desk lamp".into(),
            category_id: home.id.clone(),
            sku: "CART-LAMP-001".into(),
            images: vec![image("Desk+Lamp")],
            price: 5999,
            compare_at_price: Some(7999),
            variants: vec![],
            // Deliberately low stock so the admin low-stock report has
            // something to show in development.
            inventory: inventory(2, 3),
            attributes: BTreeMap::new(),
            tags: vec!["lamp".into(), "desk".into(), "lighting".into()],
            status: Some("active".into()),
            is_featured: false,
            seo: Default::default(),
        },
    ];

    for product in catalog {
        let created = products.create(product).await?;
        println!("seeded product: {} ({})", created.name, created.slug);
    }
    println!("catalog seed complete");
    Ok(())
}

//! Parsing and MongoDB mapping for the public/admin product list query
//! parameters (PRD sections 5.2 and 9.2).

use mongodb::bson::{doc, Document};
use serde::Deserialize;

use crate::common::{
    errors::{AppError, AppResult},
    pagination::PaginationParams,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProductSort {
    Newest,
    PriceAsc,
    PriceDesc,
    BestSelling,
    HighestRated,
    Recommended,
}

impl ProductSort {
    pub fn parse(raw: Option<&str>) -> AppResult<Self> {
        match raw.unwrap_or("recommended") {
            "newest" => Ok(Self::Newest),
            "price_asc" => Ok(Self::PriceAsc),
            "price_desc" => Ok(Self::PriceDesc),
            "best_selling" => Ok(Self::BestSelling),
            "highest_rated" => Ok(Self::HighestRated),
            "recommended" => Ok(Self::Recommended),
            other => Err(AppError::Validation(format!(
                "unknown sort '{other}' (expected newest, price_asc, price_desc, best_selling, highest_rated, recommended)"
            ))),
        }
    }

    /// MongoDB sort document for this ordering.
    ///
    /// `best_selling` has no sales data to rank by until orders exist
    /// (Phase 4), so for now it deliberately falls back to the same
    /// featured-first, then newest ordering as the featured endpoint and
    /// is labelled as such here — when order data lands, this is the one
    /// place that needs a real sales aggregation.
    pub fn sort_doc(&self) -> Document {
        match self {
            Self::Newest => doc! { "createdAt": -1 },
            Self::PriceAsc => doc! { "price": 1 },
            Self::PriceDesc => doc! { "price": -1 },
            Self::HighestRated => doc! { "rating.average": -1, "rating.count": -1, "createdAt": -1 },
            Self::BestSelling => doc! { "isFeatured": -1, "createdAt": -1 },
            Self::Recommended => doc! { "isFeatured": -1, "rating.average": -1, "createdAt": -1 },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Availability {
    InStock,
    OutOfStock,
}

impl Availability {
    pub fn parse(raw: &str) -> AppResult<Self> {
        match raw {
            "in_stock" => Ok(Self::InStock),
            "out_of_stock" => Ok(Self::OutOfStock),
            other => Err(AppError::Validation(format!(
                "unknown availability '{other}' (expected in_stock or out_of_stock)"
            ))),
        }
    }
}

/// Raw query parameters as they arrive in the URL. Prices are cents.
#[derive(Debug, Deserialize)]
pub struct RawProductQuery {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default, rename = "minPrice")]
    pub min_price: Option<String>,
    #[serde(default, rename = "maxPrice")]
    pub max_price: Option<String>,
    #[serde(default)]
    pub availability: Option<String>,
    #[serde(default, rename = "minRating")]
    pub min_rating: Option<String>,
    #[serde(default, rename = "onSale")]
    pub on_sale: Option<String>,
    #[serde(default)]
    pub featured: Option<String>,
    #[serde(default)]
    pub sort: Option<String>,
    /// Admin-only: status filter (draft|active|archived).
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub page: Option<u64>,
    #[serde(default)]
    pub limit: Option<u64>,
}

fn parse_cents(raw: Option<&str>, field: &str) -> AppResult<Option<i64>> {
    match raw {
        None => Ok(None),
        Some(v) => v
            .parse::<i64>()
            .map(Some)
            .map_err(|_| AppError::Validation(format!("{field} must be an integer number of cents"))),
    }
}

fn parse_bool(raw: Option<&str>, field: &str) -> AppResult<Option<bool>> {
    match raw {
        None => Ok(None),
        Some("true") => Ok(Some(true)),
        Some("false") => Ok(Some(false)),
        Some(_) => Err(AppError::Validation(format!(
            "{field} must be 'true' or 'false'"
        ))),
    }
}

#[derive(Debug, Clone)]
pub struct ProductQuery {
    pub q: Option<String>,
    /// Category slug or hex id, resolved to an ObjectId by the service.
    pub category: Option<String>,
    pub min_price: Option<i64>,
    pub max_price: Option<i64>,
    pub availability: Option<Availability>,
    pub min_rating: Option<f64>,
    pub on_sale: Option<bool>,
    pub featured: Option<bool>,
    pub status: Option<String>,
    pub sort: ProductSort,
    pub pagination: PaginationParams,
}

impl ProductQuery {
    pub fn parse(raw: RawProductQuery) -> AppResult<Self> {
        let min_rating = match &raw.min_rating {
            None => None,
            Some(v) => Some(v.parse::<f64>().map_err(|_| {
                AppError::Validation("minRating must be a number".into())
            })?),
        };
        if let Some(r) = min_rating {
            if !(0.0..=5.0).contains(&r) {
                return Err(AppError::Validation("minRating must be between 0 and 5".into()));
            }
        }
        let min_price = parse_cents(raw.min_price.as_deref(), "minPrice")?;
        let max_price = parse_cents(raw.max_price.as_deref(), "maxPrice")?;
        if let (Some(min), Some(max)) = (min_price, max_price) {
            if min > max {
                return Err(AppError::Validation(
                    "minPrice cannot be greater than maxPrice".into(),
                ));
            }
        }
        Ok(Self {
            q: raw.q.filter(|s| !s.trim().is_empty()),
            category: raw.category.filter(|s| !s.trim().is_empty()),
            min_price,
            max_price,
            availability: raw
                .availability
                .as_deref()
                .map(Availability::parse)
                .transpose()?,
            min_rating,
            on_sale: parse_bool(raw.on_sale.as_deref(), "onSale")?,
            featured: parse_bool(raw.featured.as_deref(), "featured")?,
            status: raw.status,
            sort: ProductSort::parse(raw.sort.as_deref())?,
            pagination: PaginationParams {
                page: raw.page.unwrap_or(1),
                limit: raw.limit.unwrap_or(20),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw() -> RawProductQuery {
        RawProductQuery {
            q: None,
            category: None,
            min_price: None,
            max_price: None,
            availability: None,
            min_rating: None,
            on_sale: None,
            featured: None,
            sort: None,
            status: None,
            page: None,
            limit: None,
        }
    }

    #[test]
    fn sort_parsing_and_defaults() {
        assert_eq!(ProductSort::parse(None).unwrap(), ProductSort::Recommended);
        assert_eq!(ProductSort::parse(Some("newest")).unwrap(), ProductSort::Newest);
        assert_eq!(ProductSort::parse(Some("price_asc")).unwrap(), ProductSort::PriceAsc);
        assert_eq!(ProductSort::parse(Some("price_desc")).unwrap(), ProductSort::PriceDesc);
        assert_eq!(ProductSort::parse(Some("best_selling")).unwrap(), ProductSort::BestSelling);
        assert_eq!(ProductSort::parse(Some("highest_rated")).unwrap(), ProductSort::HighestRated);
        assert!(ProductSort::parse(Some("cheapest")).is_err());
    }

    #[test]
    fn sort_docs_map_to_expected_fields() {
        assert_eq!(ProductSort::Newest.sort_doc(), doc! { "createdAt": -1 });
        assert_eq!(ProductSort::PriceAsc.sort_doc(), doc! { "price": 1 });
        assert_eq!(ProductSort::PriceDesc.sort_doc(), doc! { "price": -1 });
        assert!(ProductSort::HighestRated
            .sort_doc()
            .contains_key("rating.average"));
    }

    #[test]
    fn query_parsing_validates_numbers_and_ranges() {
        let mut r = raw();
        r.min_price = Some("1000".into());
        r.max_price = Some("500".into());
        assert!(ProductQuery::parse(r).is_err());

        let mut r = raw();
        r.min_price = Some("abc".into());
        assert!(ProductQuery::parse(r).is_err());

        let mut r = raw();
        r.min_rating = Some("9".into());
        assert!(ProductQuery::parse(r).is_err());

        let mut r = raw();
        r.availability = Some("maybe".into());
        assert!(ProductQuery::parse(r).is_err());

        let mut r = raw();
        r.on_sale = Some("yes".into());
        assert!(ProductQuery::parse(r).is_err());
    }

    #[test]
    fn query_parsing_happy_path() {
        let mut r = raw();
        r.q = Some(" headphones ".into());
        r.min_price = Some("1000".into());
        r.max_price = Some("5000".into());
        r.availability = Some("in_stock".into());
        r.featured = Some("true".into());
        r.page = Some(2);
        let q = ProductQuery::parse(r).unwrap();
        assert_eq!(q.q.as_deref(), Some(" headphones "));
        assert_eq!(q.min_price, Some(1000));
        assert_eq!(q.max_price, Some(5000));
        assert_eq!(q.availability, Some(Availability::InStock));
        assert_eq!(q.featured, Some(true));
        assert_eq!(q.pagination.page(), 2);
    }
}

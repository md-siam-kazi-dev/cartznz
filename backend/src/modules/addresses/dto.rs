use serde::{Deserialize, Serialize};
use validator::Validate;

use super::model::{Address, ShippingAddress};

fn rfc3339(dt: mongodb::bson::DateTime) -> String {
    chrono::DateTime::from_timestamp_millis(dt.timestamp_millis())
        .map(|c| c.to_rfc3339())
        .unwrap_or_default()
}

#[derive(Debug, Clone, Serialize)]
pub struct AddressResponse {
    pub id: String,
    pub full_name: String,
    pub phone: String,
    pub address_line1: String,
    pub address_line2: Option<String>,
    pub city: String,
    pub state: String,
    pub postal_code: String,
    pub country: String,
    pub label: String,
    pub is_default: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&Address> for AddressResponse {
    fn from(a: &Address) -> Self {
        Self {
            id: a.id.map(|id| id.to_hex()).unwrap_or_default(),
            full_name: a.full_name.clone(),
            phone: a.phone.clone(),
            address_line1: a.address_line1.clone(),
            address_line2: a.address_line2.clone(),
            city: a.city.clone(),
            state: a.state.clone(),
            postal_code: a.postal_code.clone(),
            country: a.country.clone(),
            label: a.label.clone(),
            is_default: a.is_default,
            created_at: rfc3339(a.created_at),
            updated_at: rfc3339(a.updated_at),
        }
    }
}

impl From<Address> for AddressResponse {
    fn from(a: Address) -> Self {
        Self::from(&a)
    }
}

/// Create/update payload (full replace on update). Both camelCase
/// (database naming) and the snake_case API spelling are accepted.
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct AddressInput {
    #[validate(length(min = 1, max = 120, message = "full_name is required"))]
    #[serde(alias = "fullName")]
    pub full_name: String,
    #[validate(length(min = 5, max = 32, message = "a valid phone number is required"))]
    pub phone: String,
    #[validate(length(min = 1, max = 200, message = "address_line1 is required"))]
    #[serde(alias = "addressLine1")]
    pub address_line1: String,
    #[serde(default, alias = "addressLine2")]
    pub address_line2: Option<String>,
    #[validate(length(min = 1, max = 120, message = "city is required"))]
    pub city: String,
    #[validate(length(min = 1, max = 120, message = "state is required"))]
    pub state: String,
    #[validate(length(min = 1, max = 32, message = "postal_code is required"))]
    #[serde(alias = "postalCode")]
    pub postal_code: String,
    #[validate(length(min = 2, max = 120, message = "country is required"))]
    pub country: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default, alias = "isDefault")]
    pub is_default: bool,
}

impl AddressInput {
    pub fn into_shipping_address(self) -> ShippingAddress {
        ShippingAddress {
            full_name: self.full_name.trim().to_string(),
            phone: self.phone.trim().to_string(),
            address_line1: self.address_line1.trim().to_string(),
            address_line2: self
                .address_line2
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty()),
            city: self.city.trim().to_string(),
            state: self.state.trim().to_string(),
            postal_code: self.postal_code.trim().to_string(),
            country: self.country.trim().to_string(),
        }
    }
}

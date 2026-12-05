use serde::Deserialize;
use validator::{Validate, ValidationError};

use super::model::{ShippingSettings, StoreSettings, TaxSettings};

/// The store is USD-only (product decision): any other currency is a
/// validation error.
fn validate_usd(currency: &str) -> Result<(), ValidationError> {
    if currency == "USD" {
        Ok(())
    } else {
        let mut err = ValidationError::new("unsupported_currency");
        err.message = Some(std::borrow::Cow::from(
            "currency must be USD; the store sells in USD only",
        ));
        Err(err)
    }
}

/// Update payload for PUT /admin/settings — mirrors `StoreSettings`
/// field for field (same camelCase wire shape as the GET response).
#[derive(Debug, Clone, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSettingsRequest {
    #[validate(length(
        min = 2,
        max = 100,
        message = "store name must be 2-100 characters"
    ))]
    pub store_name: String,
    #[validate(custom(function = "validate_usd"))]
    pub currency: String,
    #[validate(length(min = 1, max = 50, message = "market must be 1-50 characters"))]
    pub market: String,
    #[validate(email(message = "a valid support email is required"))]
    pub support_email: String,
    #[serde(default)]
    #[validate(length(
        max = 30,
        message = "support phone must be at most 30 characters"
    ))]
    pub support_phone: Option<String>,
    #[validate(nested)]
    pub shipping: ShippingSettingsInput,
    #[validate(nested)]
    pub tax: TaxSettingsInput,
}

#[derive(Debug, Clone, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct ShippingSettingsInput {
    #[validate(range(
        min = 0,
        max = 10_000_000,
        message = "default shipping cost must be between 0 and 10000000 cents"
    ))]
    pub default_shipping_cost: i64,
    #[validate(range(
        min = 0,
        max = 10_000_000,
        message = "free shipping threshold must be between 0 and 10000000 cents"
    ))]
    pub free_shipping_threshold: i64,
}

#[derive(Debug, Clone, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct TaxSettingsInput {
    pub enabled: bool,
    #[validate(range(
        min = 0.0,
        max = 100.0,
        message = "tax rate must be between 0 and 100"
    ))]
    pub rate: f64,
}

impl UpdateSettingsRequest {
    /// The validated payload as the stored settings value. Text
    /// fields are trimmed; a blank support phone becomes `None`.
    pub fn into_settings(self) -> StoreSettings {
        StoreSettings {
            store_name: self.store_name.trim().to_string(),
            currency: self.currency,
            market: self.market.trim().to_string(),
            support_email: self.support_email.trim().to_string(),
            support_phone: self
                .support_phone
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty()),
            shipping: ShippingSettings {
                default_shipping_cost: self.shipping.default_shipping_cost,
                free_shipping_threshold: self.shipping.free_shipping_threshold,
            },
            tax: TaxSettings {
                enabled: self.tax.enabled,
                rate: self.tax.rate,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid() -> UpdateSettingsRequest {
        UpdateSettingsRequest {
            store_name: "Cartznz".to_string(),
            currency: "USD".to_string(),
            market: "Global".to_string(),
            support_email: "support@example.com".to_string(),
            support_phone: None,
            shipping: ShippingSettingsInput {
                default_shipping_cost: 999,
                free_shipping_threshold: 7500,
            },
            tax: TaxSettingsInput {
                enabled: false,
                rate: 0.0,
            },
        }
    }

    #[test]
    fn valid_payload_passes() {
        assert!(valid().validate().is_ok());
        let mut req = valid();
        req.support_phone = Some("+1 415 555 2671".to_string());
        req.tax = TaxSettingsInput {
            enabled: true,
            rate: 7.5,
        };
        assert!(req.validate().is_ok());
    }

    #[test]
    fn non_usd_currency_is_rejected() {
        let mut req = valid();
        req.currency = "EUR".to_string();
        assert!(req.validate().is_err());
        req.currency = "usd".to_string();
        assert!(req.validate().is_err());
    }

    #[test]
    fn negative_or_huge_shipping_is_rejected() {
        let mut req = valid();
        req.shipping.default_shipping_cost = -1;
        assert!(req.validate().is_err());

        let mut req = valid();
        req.shipping.free_shipping_threshold = -100;
        assert!(req.validate().is_err());

        let mut req = valid();
        req.shipping.default_shipping_cost = 10_000_001;
        assert!(req.validate().is_err());

        let mut req = valid();
        req.shipping.default_shipping_cost = 0;
        req.shipping.free_shipping_threshold = 10_000_000;
        assert!(req.validate().is_ok());
    }

    #[test]
    fn tax_rate_bounds() {
        let mut req = valid();
        req.tax.rate = 100.1;
        assert!(req.validate().is_err());
        req.tax.rate = -0.5;
        assert!(req.validate().is_err());
        req.tax.rate = 100.0;
        assert!(req.validate().is_ok());
    }

    #[test]
    fn name_email_and_phone_rules() {
        let mut req = valid();
        req.store_name = "A".to_string();
        assert!(req.validate().is_err());

        let mut req = valid();
        req.support_email = "not-an-email".to_string();
        assert!(req.validate().is_err());

        let mut req = valid();
        req.support_phone = Some("1".repeat(31));
        assert!(req.validate().is_err());

        let mut req = valid();
        req.market = String::new();
        assert!(req.validate().is_err());
    }
}

use mongodb::bson::{oid::ObjectId, DateTime};
use validator::Validate;

use crate::common::errors::{AppError, AppResult};

use super::{
    dto::{AddressInput, AddressResponse},
    model::Address,
    repository::AddressRepository,
};

#[derive(Clone)]
pub struct AddressService {
    addresses: AddressRepository,
}

impl AddressService {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            addresses: AddressRepository::new(db),
        }
    }

    pub fn repository(&self) -> &AddressRepository {
        &self.addresses
    }

    fn parse_id(raw: &str) -> AppResult<ObjectId> {
        ObjectId::parse_str(raw)
            .map_err(|_| AppError::NotFound("address not found".to_string()))
    }

    pub async fn list(&self, user_id: ObjectId) -> AppResult<Vec<AddressResponse>> {
        Ok(self
            .addresses
            .list_for_user(user_id)
            .await?
            .iter()
            .map(AddressResponse::from)
            .collect())
    }

    /// Load one of the user's own addresses (404 for anyone else's).
    pub async fn get_owned(&self, user_id: ObjectId, raw_id: &str) -> AppResult<Address> {
        let id = Self::parse_id(raw_id)?;
        self.addresses
            .find_for_user(user_id, id)
            .await?
            .ok_or_else(|| AppError::NotFound("address not found".to_string()))
    }

    pub async fn create(
        &self,
        user_id: ObjectId,
        input: AddressInput,
    ) -> AppResult<AddressResponse> {
        input
            .validate()
            .map_err(|e| AppError::Validation(e.to_string()))?;
        let existing = self.addresses.count_for_user(user_id).await?;
        // The first address is always the default; an explicit
        // is_default=true (or the first address) unsets the others.
        let make_default = input.is_default || existing == 0;
        if make_default {
            self.addresses.unset_all_defaults(user_id).await?;
        }
        let now = DateTime::now();
        let shipping = input.clone().into_shipping_address();
        let address = Address {
            id: None,
            user_id,
            full_name: shipping.full_name,
            phone: shipping.phone,
            address_line1: shipping.address_line1,
            address_line2: shipping.address_line2,
            city: shipping.city,
            state: shipping.state,
            postal_code: shipping.postal_code,
            country: shipping.country,
            label: input
                .label
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| "Home".to_string()),
            is_default: make_default,
            created_at: now,
            updated_at: now,
        };
        let id = self.addresses.insert(&address).await?;
        let mut stored = address;
        stored.id = Some(id);
        Ok(AddressResponse::from(&stored))
    }

    pub async fn update(
        &self,
        user_id: ObjectId,
        raw_id: &str,
        input: AddressInput,
    ) -> AppResult<AddressResponse> {
        input
            .validate()
            .map_err(|e| AppError::Validation(e.to_string()))?;
        let mut address = self.get_owned(user_id, raw_id).await?;
        if input.is_default && !address.is_default {
            self.addresses.unset_all_defaults(user_id).await?;
        }
        let shipping = input.clone().into_shipping_address();
        address.full_name = shipping.full_name;
        address.phone = shipping.phone;
        address.address_line1 = shipping.address_line1;
        address.address_line2 = shipping.address_line2;
        address.city = shipping.city;
        address.state = shipping.state;
        address.postal_code = shipping.postal_code;
        address.country = shipping.country;
        if let Some(label) = input.label.map(|v| v.trim().to_string()).filter(|v| !v.is_empty()) {
            address.label = label;
        }
        address.is_default = input.is_default || address.is_default;
        address.updated_at = DateTime::now();
        self.addresses.replace(&address).await?;
        Ok(AddressResponse::from(&address))
    }

    pub async fn delete(&self, user_id: ObjectId, raw_id: &str) -> AppResult<()> {
        let address = self.get_owned(user_id, raw_id).await?;
        let id = address.id.unwrap_or_default();
        self.addresses.delete(user_id, id).await?;
        // Deleting the default promotes the oldest remaining address.
        if address.is_default {
            if let Some(mut next) = self.addresses.oldest_for_user(user_id).await? {
                next.is_default = true;
                next.updated_at = DateTime::now();
                self.addresses.replace(&next).await?;
            }
        }
        Ok(())
    }
}

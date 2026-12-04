//! Admin customer management (Phase 5) — PRD section 6.6.
//!
//! Customers are users with role `customer`. Blocking a customer
//! sets `isActive = false` AND revokes every refresh token they
//! hold, so an active session dies immediately (their next refresh
//! fails and the API client logs them out). Admins can never be
//! blocked through this endpoint — neither themselves nor another
//! admin. `passwordHash` is never exposed: all shapes derive from
//! `UserResponse`, which has no hash field.

use mongodb::bson::{doc, oid::ObjectId, Bson, Document};
use serde::{Deserialize, Serialize};

use crate::{
    common::{
        errors::{AppError, AppResult},
        pagination::PaginationParams,
        responses::PaginatedData,
    },
    modules::{
        addresses::repository::AddressRepository,
        audit::{model::change_doc, service::AuditService},
        auth::repository::AuthRepository,
        orders::{dto::OrderResponse, repository::OrderRepository},
    },
};

use super::{
    dto::UserResponse,
    model::{ROLE_ADMIN, ROLE_CUSTOMER},
    repository::UserRepository,
};

#[derive(Debug, Deserialize)]
pub struct AdminCustomerQuery {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default, alias = "isActive")]
    pub is_active: Option<bool>,
    #[serde(default)]
    pub page: Option<u64>,
    #[serde(default)]
    pub limit: Option<u64>,
}

impl AdminCustomerQuery {
    /// Pagination as the shared value type. `page`/`limit` are direct
    /// fields rather than a `#[serde(flatten)]` PaginationParams:
    /// serde_urlencoded cannot coerce numbers inside a flattened
    /// struct ("invalid type: string \"1\", expected u64"), which
    /// made every paginated admin request fail with 400.
    pub fn pagination(&self) -> PaginationParams {
        PaginationParams {
            page: self.page.unwrap_or(1),
            limit: self.limit.unwrap_or(20),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AdminCustomerListItem {
    #[serde(flatten)]
    pub user: UserResponse,
    pub order_count: u64,
    pub paid_order_count: u64,
    /// Total spent in cents, from paid / partially-refunded orders.
    pub total_spent: i64,
}

#[derive(Debug, Serialize)]
pub struct AdminCustomerDetail {
    #[serde(flatten)]
    pub user: UserResponse,
    pub order_count: u64,
    pub paid_order_count: u64,
    pub total_spent: i64,
    pub addresses_count: u64,
    pub orders: PaginatedData<OrderResponse>,
}

#[derive(Debug, Deserialize)]
pub struct SetCustomerStatusRequest {
    #[serde(alias = "isActive")]
    pub is_active: bool,
}

#[derive(Clone)]
pub struct AdminCustomerService {
    users: UserRepository,
    orders: OrderRepository,
    addresses: AddressRepository,
    auth: AuthRepository,
    audit: AuditService,
}

impl AdminCustomerService {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            users: UserRepository::new(db),
            orders: OrderRepository::new(db),
            addresses: AddressRepository::new(db),
            auth: AuthRepository::new(db),
            audit: AuditService::new(db),
        }
    }

    fn parse_id(raw: &str) -> AppResult<ObjectId> {
        ObjectId::parse_str(raw)
            .map_err(|_| AppError::NotFound("customer not found".to_string()))
    }

    pub async fn list(
        &self,
        query: &AdminCustomerQuery,
    ) -> AppResult<PaginatedData<AdminCustomerListItem>> {
        let mut conditions: Vec<Document> = vec![doc! { "role": ROLE_CUSTOMER }];
        if let Some(active) = query.is_active {
            conditions.push(doc! { "isActive": active });
        }
        if let Some(q) = query.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            let pattern = crate::modules::orders::admin::regex_escape(q);
            conditions.push(doc! {
                "$or": [
                    { "name": { "$regex": &pattern, "$options": "i" } },
                    { "email": { "$regex": &pattern, "$options": "i" } },
                    { "phone": { "$regex": &pattern, "$options": "i" } },
                ]
            });
        }
        let filter = doc! { "$and": conditions };
        let pagination = query.pagination();
        let (users, total) = self
            .users
            .list_admin(filter, pagination.skip(), pagination.limit())
            .await?;

        let mut items = Vec::with_capacity(users.len());
        for user in &users {
            let uid = user.id.unwrap_or_default();
            let (order_count, paid_order_count, total_spent) =
                self.orders.stats_for_user(uid).await?;
            items.push(AdminCustomerListItem {
                user: UserResponse::from(user),
                order_count,
                paid_order_count,
                total_spent,
            });
        }
        Ok(PaginatedData {
            items,
            pagination: pagination.meta(total),
        })
    }

    pub async fn detail(
        &self,
        raw_id: &str,
        pagination: &PaginationParams,
    ) -> AppResult<AdminCustomerDetail> {
        let id = Self::parse_id(raw_id)?;
        let user = self
            .users
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("customer not found".to_string()))?;
        let (order_count, paid_order_count, total_spent) =
            self.orders.stats_for_user(id).await?;
        let addresses_count = self.addresses.count_for_user(id).await?;
        let (orders, orders_total) = self
            .orders
            .list_for_user(id, pagination.skip(), pagination.limit())
            .await?;
        Ok(AdminCustomerDetail {
            user: UserResponse::from(&user),
            order_count,
            paid_order_count,
            total_spent,
            addresses_count,
            orders: PaginatedData {
                items: orders.iter().map(OrderResponse::from).collect(),
                pagination: pagination.meta(orders_total),
            },
        })
    }

    /// Block or unblock a customer. Blocking also revokes all of
    /// their refresh tokens. Guards (422): an admin cannot block
    /// themselves, and admins cannot be blocked at all.
    pub async fn set_status(
        &self,
        admin_id: ObjectId,
        raw_id: &str,
        is_active: bool,
    ) -> AppResult<UserResponse> {
        let id = Self::parse_id(raw_id)?;
        let user = self
            .users
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("customer not found".to_string()))?;

        if !is_active {
            if id == admin_id {
                return Err(AppError::Validation(
                    "you cannot block your own admin account".into(),
                ));
            }
            if user.role == ROLE_ADMIN {
                return Err(AppError::Validation(
                    "admin accounts cannot be blocked".into(),
                ));
            }
        }

        let previous = user.is_active;
        self.users.set_active(id, is_active).await?;
        if !is_active {
            self.auth.revoke_all_for_user(id).await?;
        }

        self.audit
            .record(
                admin_id,
                if is_active {
                    "customer.unblocked"
                } else {
                    "customer.blocked"
                },
                "user",
                id.to_hex(),
                change_doc(&[(
                    "isActive",
                    Bson::Boolean(previous),
                    Bson::Boolean(is_active),
                )]),
            )
            .await;

        let mut updated = user;
        updated.is_active = is_active;
        Ok(UserResponse::from(&updated))
    }
}

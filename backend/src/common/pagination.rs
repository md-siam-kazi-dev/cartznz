use serde::{Deserialize, Serialize};

fn default_page() -> u64 {
    1
}
fn default_limit() -> u64 {
    20
}

#[derive(Debug, Clone, Deserialize)]
pub struct PaginationParams {
    #[serde(default = "default_page")]
    pub page: u64,
    #[serde(default = "default_limit")]
    pub limit: u64,
}

impl Default for PaginationParams {
    fn default() -> Self {
        Self { page: 1, limit: 20 }
    }
}

impl PaginationParams {
    pub fn page(&self) -> u64 {
        self.page.max(1)
    }
    pub fn limit(&self) -> u64 {
        self.limit.clamp(1, 100)
    }
    pub fn skip(&self) -> u64 {
        (self.page() - 1) * self.limit()
    }
    pub fn meta(&self, total_items: u64) -> PaginationMeta {
        let limit = self.limit();
        PaginationMeta {
            page: self.page(),
            limit,
            total_items,
            total_pages: if limit == 0 {
                0
            } else {
                total_items.div_ceil(limit)
            },
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PaginationMeta {
    pub page: u64,
    pub limit: u64,
    pub total_items: u64,
    pub total_pages: u64,
}

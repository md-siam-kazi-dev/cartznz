use mongodb::bson::{oid::ObjectId, DateTime};
use validator::Validate;

use crate::common::{
    errors::{AppError, AppResult},
    slug::{slugify, suffixed_slug},
};

use super::{
    dto::{CategoryResponse, CreateCategoryRequest, UpdateCategoryRequest},
    model::Category,
    repository::CategoryRepository,
};

#[derive(Clone)]
pub struct CategoryService {
    repo: CategoryRepository,
}

impl CategoryService {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            repo: CategoryRepository::new(db),
        }
    }

    pub fn repository(&self) -> &CategoryRepository {
        &self.repo
    }

    fn validate<T: Validate>(input: &T) -> AppResult<()> {
        input
            .validate()
            .map_err(|e| AppError::Validation(e.to_string()))
    }

    fn parse_id(raw: &str, field: &str) -> AppResult<ObjectId> {
        ObjectId::parse_str(raw)
            .map_err(|_| AppError::Validation(format!("{field} is not a valid id")))
    }

    /// First free slug for `base`, checking the database attempt by
    /// attempt with the shared suffix scheme (`base`, `base-2`, …).
    async fn unique_slug(&self, base: &str, exclude: Option<ObjectId>) -> AppResult<String> {
        let mut attempt = 1;
        loop {
            let candidate = suffixed_slug(base, attempt);
            if !self.repo.slug_exists(&candidate, exclude).await? {
                return Ok(candidate);
            }
            attempt += 1;
        }
    }

    async fn resolve_parent(&self, raw: Option<&str>) -> AppResult<Option<ObjectId>> {
        match raw {
            None => Ok(None),
            Some(raw) => {
                let id = Self::parse_id(raw, "parent_id")?;
                self.repo
                    .find_by_id(id)
                    .await?
                    .ok_or_else(|| AppError::Validation("parent category does not exist".into()))?;
                Ok(Some(id))
            }
        }
    }

    /// Walk the ancestor chain of `candidate_parent` and reject if
    /// `category_id` appears in it (or is the parent itself) — that
    /// would create a circular parent/child relationship.
    async fn ensure_no_cycle(
        &self,
        category_id: ObjectId,
        candidate_parent: ObjectId,
    ) -> AppResult<()> {
        let mut current = Some(candidate_parent);
        let mut guard = 0;
        while let Some(id) = current {
            if id == category_id {
                return Err(AppError::Validation(
                    "a category cannot be its own ancestor (circular parent)".into(),
                ));
            }
            guard += 1;
            if guard > 100 {
                return Err(AppError::Internal("category hierarchy too deep".into()));
            }
            current = self
                .repo
                .find_by_id(id)
                .await?
                .and_then(|c| c.parent_id);
        }
        Ok(())
    }

    pub async fn list_public(&self) -> AppResult<Vec<CategoryResponse>> {
        Ok(self
            .repo
            .list(true)
            .await?
            .iter()
            .map(CategoryResponse::from)
            .collect())
    }

    pub async fn list_all(&self) -> AppResult<Vec<CategoryResponse>> {
        Ok(self
            .repo
            .list(false)
            .await?
            .iter()
            .map(CategoryResponse::from)
            .collect())
    }

    pub async fn get_public_by_slug(&self, slug: &str) -> AppResult<CategoryResponse> {
        let category = self
            .repo
            .find_by_slug(slug, true)
            .await?
            .ok_or_else(|| AppError::NotFound("category not found".to_string()))?;
        Ok(CategoryResponse::from(&category))
    }

    pub async fn create(&self, input: CreateCategoryRequest) -> AppResult<CategoryResponse> {
        Self::validate(&input)?;
        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err(AppError::Validation("name is required".into()));
        }
        let parent_id = self.resolve_parent(input.parent_id.as_deref()).await?;
        let base = match &input.slug {
            Some(s) if !s.trim().is_empty() => slugify(s),
            _ => slugify(&name),
        };
        let slug = self.unique_slug(&base, None).await?;
        let now = DateTime::now();
        let category = Category {
            id: None,
            name,
            slug,
            description: input.description,
            image: input.image,
            parent_id,
            is_active: input.is_active.unwrap_or(true),
            sort_order: input.sort_order.unwrap_or(0),
            created_at: now,
            updated_at: now,
        };
        let id = self.repo.insert(&category).await?;
        let mut created = category;
        created.id = Some(id);
        Ok(CategoryResponse::from(&created))
    }

    pub async fn update(
        &self,
        id_raw: &str,
        input: UpdateCategoryRequest,
    ) -> AppResult<CategoryResponse> {
        Self::validate(&input)?;
        let id = Self::parse_id(id_raw, "id")?;
        let mut category = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("category not found".to_string()))?;

        if let Some(name) = input.name {
            let name = name.trim().to_string();
            if name.is_empty() {
                return Err(AppError::Validation("name is required".into()));
            }
            category.name = name;
        }
        if let Some(slug) = input.slug {
            let base = slugify(&slug);
            category.slug = self.unique_slug(&base, Some(id)).await?;
        }
        if input.description.is_some() {
            category.description = input.description;
        }
        if input.image.is_some() {
            category.image = input.image;
        }
        if input.clear_parent {
            category.parent_id = None;
        } else if let Some(raw_parent) = &input.parent_id {
            let parent_id = self.resolve_parent(Some(raw_parent)).await?;
            if let Some(pid) = parent_id {
                self.ensure_no_cycle(id, pid).await?;
            }
            category.parent_id = parent_id;
        }
        if let Some(is_active) = input.is_active {
            category.is_active = is_active;
        }
        if let Some(sort_order) = input.sort_order {
            category.sort_order = sort_order;
        }
        category.updated_at = DateTime::now();
        self.repo.replace(&category).await?;
        Ok(CategoryResponse::from(&category))
    }

    pub async fn delete(&self, id_raw: &str) -> AppResult<()> {
        let id = Self::parse_id(id_raw, "id")?;
        self.repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("category not found".to_string()))?;
        if self.repo.count_products(id).await? > 0 {
            return Err(AppError::Conflict(
                "category is used by products and cannot be deleted".into(),
            ));
        }
        if self.repo.count_children(id).await? > 0 {
            return Err(AppError::Conflict(
                "category has subcategories and cannot be deleted".into(),
            ));
        }
        self.repo.delete(id).await
    }
}

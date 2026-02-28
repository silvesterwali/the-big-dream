use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub message: String,
    pub data: T,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<PaginationMeta>,
}

#[derive(Debug, Serialize)]
pub struct PaginationMeta {
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
}

impl<T> ApiResponse<T> {
    pub fn ok(message: impl Into<String>, data: T) -> Self {
        ApiResponse {
            message: message.into(),
            data,
            meta: None,
        }
    }
    pub fn with_meta(
        message: impl Into<String>,
        data: T,
        meta: PaginationMeta,
    ) -> Self {
        ApiResponse {
            message: message.into(),
            data: data,
            meta: Some(meta),
        }
    }
}

impl<T> ApiResponse<Vec<T>> {
    pub fn paginated(
        message: impl Into<String>,
        data: Vec<T>,
        total: i64,
        page: i64,
        per_page: i64,
    ) -> Self {
        Self::with_meta(
            message,
            data,
            PaginationMeta {
                total,
                page,
                per_page,
            },
        )
    }
}

use crate::application::sales_service;
use crate::domain::error::ApplicationErrorPayload;
use crate::domain::models::{
    CreateSaleInput, CreateSaleReturnInput, PagedResult, SaleRecord, SaleReturnRecord,
};
use crate::infrastructure::database::DatabaseHandle;
use tauri::State;

#[tauri::command]
pub fn create_sale(
    database_state: State<'_, DatabaseHandle>,
    input: CreateSaleInput,
) -> Result<SaleRecord, ApplicationErrorPayload> {
    sales_service::create_sale(&database_state, input).map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn void_sale(
    database_state: State<'_, DatabaseHandle>,
    sale_id: String,
) -> Result<SaleRecord, ApplicationErrorPayload> {
    sales_service::void_sale(&database_state, &sale_id).map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn list_recent_sales(
    database_state: State<'_, DatabaseHandle>,
    limit: Option<usize>,
) -> Result<Vec<SaleRecord>, ApplicationErrorPayload> {
    sales_service::list_recent_sales(&database_state, limit)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn search_sales(
    database_state: State<'_, DatabaseHandle>,
    search_query: Option<String>,
    limit: Option<usize>,
    offset: Option<usize>,
) -> Result<PagedResult<SaleRecord>, ApplicationErrorPayload> {
    sales_service::search_sales(&database_state, search_query, limit, offset)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn create_sale_return(
    database_state: State<'_, DatabaseHandle>,
    input: CreateSaleReturnInput,
) -> Result<SaleReturnRecord, ApplicationErrorPayload> {
    sales_service::create_sale_return(&database_state, input)
        .map_err(ApplicationErrorPayload::from)
}

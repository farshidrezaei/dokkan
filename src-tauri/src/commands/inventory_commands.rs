use crate::application::inventory_service;
use crate::domain::error::ApplicationErrorPayload;
use crate::domain::models::{
    BulkPricePreviewItem, BulkPriceUpdateInput, BulkPriceUpdateResult, CategoryRecord,
    CreatePurchaseInvoiceInput, PagedResult, PriceHistoryRecord, ProductInput, ProductRecord,
    ProductSearchFilter, PurchaseInvoiceRecord, RenameCategoryInput, StockMovementRecord,
};
use crate::infrastructure::database::DatabaseHandle;
use tauri::State;

#[tauri::command]
pub fn list_categories(
    database_state: State<'_, DatabaseHandle>,
) -> Result<Vec<CategoryRecord>, ApplicationErrorPayload> {
    inventory_service::list_categories(&database_state).map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn create_category(
    database_state: State<'_, DatabaseHandle>,
    name: String,
) -> Result<CategoryRecord, ApplicationErrorPayload> {
    inventory_service::create_category(&database_state, &name)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn rename_category(
    database_state: State<'_, DatabaseHandle>,
    input: RenameCategoryInput,
) -> Result<CategoryRecord, ApplicationErrorPayload> {
    inventory_service::rename_category(&database_state, input)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn delete_category(
    database_state: State<'_, DatabaseHandle>,
    category_id: String,
) -> Result<(), ApplicationErrorPayload> {
    inventory_service::delete_category(&database_state, &category_id)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn list_products(
    database_state: State<'_, DatabaseHandle>,
    include_archived: bool,
) -> Result<Vec<ProductRecord>, ApplicationErrorPayload> {
    inventory_service::list_products(&database_state, include_archived)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn search_products(
    database_state: State<'_, DatabaseHandle>,
    filter: ProductSearchFilter,
) -> Result<PagedResult<ProductRecord>, ApplicationErrorPayload> {
    inventory_service::search_products(&database_state, filter)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn find_product_by_barcode(
    database_state: State<'_, DatabaseHandle>,
    barcode: String,
) -> Result<Option<ProductRecord>, ApplicationErrorPayload> {
    inventory_service::find_product_by_barcode(&database_state, &barcode)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn save_product(
    database_state: State<'_, DatabaseHandle>,
    input: ProductInput,
) -> Result<ProductRecord, ApplicationErrorPayload> {
    inventory_service::save_product(&database_state, input)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn set_product_archived(
    database_state: State<'_, DatabaseHandle>,
    product_id: String,
    is_archived: bool,
) -> Result<(), ApplicationErrorPayload> {
    inventory_service::set_product_archived(&database_state, &product_id, is_archived)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn preview_bulk_price_update(
    database_state: State<'_, DatabaseHandle>,
    input: BulkPriceUpdateInput,
) -> Result<Vec<BulkPricePreviewItem>, ApplicationErrorPayload> {
    inventory_service::preview_bulk_price_update(&database_state, input)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn apply_bulk_price_update(
    database_state: State<'_, DatabaseHandle>,
    input: BulkPriceUpdateInput,
) -> Result<BulkPriceUpdateResult, ApplicationErrorPayload> {
    inventory_service::apply_bulk_price_update(&database_state, input)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn list_price_history(
    database_state: State<'_, DatabaseHandle>,
    product_id: String,
) -> Result<Vec<PriceHistoryRecord>, ApplicationErrorPayload> {
    inventory_service::list_price_history(&database_state, &product_id)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn list_stock_movements(
    database_state: State<'_, DatabaseHandle>,
    product_id: String,
    limit: Option<usize>,
) -> Result<Vec<StockMovementRecord>, ApplicationErrorPayload> {
    inventory_service::list_stock_movements(&database_state, &product_id, limit)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn create_purchase_invoice(
    database_state: State<'_, DatabaseHandle>,
    input: CreatePurchaseInvoiceInput,
) -> Result<PurchaseInvoiceRecord, ApplicationErrorPayload> {
    inventory_service::create_purchase_invoice(&database_state, input)
        .map_err(ApplicationErrorPayload::from)
}

#[tauri::command]
pub fn list_purchase_invoices(
    database_state: State<'_, DatabaseHandle>,
    limit: Option<usize>,
) -> Result<Vec<PurchaseInvoiceRecord>, ApplicationErrorPayload> {
    inventory_service::list_purchase_invoices(&database_state, limit)
        .map_err(ApplicationErrorPayload::from)
}

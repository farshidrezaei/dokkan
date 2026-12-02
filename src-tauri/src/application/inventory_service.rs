use crate::domain::error::ApplicationError;
use crate::domain::models::{
    BulkPricePreviewItem, BulkPriceUpdateInput, BulkPriceUpdateResult, CategoryRecord,
    CreatePurchaseInvoiceInput, PagedResult, PriceHistoryRecord, ProductInput, ProductRecord,
    ProductSearchFilter, PurchaseInvoiceRecord, RenameCategoryInput, StockMovementRecord,
};
use crate::domain::validation::{
    validate_bulk_price_percentage, validate_product_input, validate_purchase_invoice_input,
    validate_required_text, MAXIMUM_SHOP_NAME_LENGTH,
};
use crate::infrastructure::{database::DatabaseHandle, inventory_repository, settings_repository};

pub fn list_categories(
    database_handle: &DatabaseHandle,
) -> Result<Vec<CategoryRecord>, ApplicationError> {
    inventory_repository::list_categories(database_handle)
}

pub fn create_category(
    database_handle: &DatabaseHandle,
    name: &str,
) -> Result<CategoryRecord, ApplicationError> {
    validate_required_text(name, 1, MAXIMUM_SHOP_NAME_LENGTH)?;
    inventory_repository::create_category(database_handle, name)
}

pub fn rename_category(
    database_handle: &DatabaseHandle,
    input: RenameCategoryInput,
) -> Result<CategoryRecord, ApplicationError> {
    validate_required_text(&input.category_id, 1, 80)?;
    validate_required_text(&input.name, 1, MAXIMUM_SHOP_NAME_LENGTH)?;
    inventory_repository::rename_category(database_handle, &input.category_id, &input.name)
}

pub fn delete_category(
    database_handle: &DatabaseHandle,
    category_id: &str,
) -> Result<(), ApplicationError> {
    validate_required_text(category_id, 1, 80)?;
    inventory_repository::delete_category(database_handle, category_id)
}

pub fn list_products(
    database_handle: &DatabaseHandle,
    include_archived: bool,
) -> Result<Vec<ProductRecord>, ApplicationError> {
    let configuration = settings_repository::load_shop_configuration(database_handle)?;
    inventory_repository::list_products(
        database_handle,
        include_archived,
        configuration.stale_price_threshold_days,
    )
}

pub fn search_products(
    database_handle: &DatabaseHandle,
    filter: ProductSearchFilter,
) -> Result<PagedResult<ProductRecord>, ApplicationError> {
    let configuration = settings_repository::load_shop_configuration(database_handle)?;
    inventory_repository::search_products(
        database_handle,
        &filter,
        configuration.stale_price_threshold_days,
    )
}

pub fn find_product_by_barcode(
    database_handle: &DatabaseHandle,
    barcode: &str,
) -> Result<Option<ProductRecord>, ApplicationError> {
    validate_required_text(barcode, 1, 100)?;
    let configuration = settings_repository::load_shop_configuration(database_handle)?;
    inventory_repository::find_product_by_barcode(
        database_handle,
        barcode,
        configuration.stale_price_threshold_days,
    )
}

pub fn save_product(
    database_handle: &DatabaseHandle,
    input: ProductInput,
) -> Result<ProductRecord, ApplicationError> {
    validate_product_input(&input)?;
    let configuration = settings_repository::load_shop_configuration(database_handle)?;
    inventory_repository::upsert_product(
        database_handle,
        &input,
        configuration.stale_price_threshold_days,
    )
}

pub fn set_product_archived(
    database_handle: &DatabaseHandle,
    product_id: &str,
    is_archived: bool,
) -> Result<(), ApplicationError> {
    validate_required_text(product_id, 1, 80)?;
    inventory_repository::set_product_archived(database_handle, product_id, is_archived)
}

pub fn preview_bulk_price_update(
    database_handle: &DatabaseHandle,
    input: BulkPriceUpdateInput,
) -> Result<Vec<BulkPricePreviewItem>, ApplicationError> {
    validate_bulk_price_percentage(input.percentage_change)?;
    let configuration = settings_repository::load_shop_configuration(database_handle)?;
    inventory_repository::preview_bulk_price_update(
        database_handle,
        input.category_id.as_deref(),
        input.percentage_change,
        input.rounding_strategy,
        input.should_only_update_stale,
        configuration.stale_price_threshold_days,
    )
}

pub fn apply_bulk_price_update(
    database_handle: &DatabaseHandle,
    input: BulkPriceUpdateInput,
) -> Result<BulkPriceUpdateResult, ApplicationError> {
    validate_bulk_price_percentage(input.percentage_change)?;
    let configuration = settings_repository::load_shop_configuration(database_handle)?;
    let updated_count = inventory_repository::apply_bulk_price_update(
        database_handle,
        input.category_id.as_deref(),
        input.percentage_change,
        input.rounding_strategy,
        input.should_only_update_stale,
        configuration.stale_price_threshold_days,
    )?;
    Ok(BulkPriceUpdateResult { updated_count })
}

pub fn list_price_history(
    database_handle: &DatabaseHandle,
    product_id: &str,
) -> Result<Vec<PriceHistoryRecord>, ApplicationError> {
    validate_required_text(product_id, 1, 80)?;
    inventory_repository::list_price_history(database_handle, product_id)
}

pub fn list_stock_movements(
    database_handle: &DatabaseHandle,
    product_id: &str,
    limit: Option<usize>,
) -> Result<Vec<StockMovementRecord>, ApplicationError> {
    validate_required_text(product_id, 1, 80)?;
    inventory_repository::list_stock_movements(
        database_handle,
        product_id,
        limit.unwrap_or(50).min(200),
    )
}

pub fn create_purchase_invoice(
    database_handle: &DatabaseHandle,
    input: CreatePurchaseInvoiceInput,
) -> Result<PurchaseInvoiceRecord, ApplicationError> {
    validate_purchase_invoice_input(&input)?;
    inventory_repository::create_purchase_invoice(database_handle, &input)
}

pub fn list_purchase_invoices(
    database_handle: &DatabaseHandle,
    limit: Option<usize>,
) -> Result<Vec<PurchaseInvoiceRecord>, ApplicationError> {
    inventory_repository::list_purchase_invoices(database_handle, limit.unwrap_or(30).min(100))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::pricing::PriceRoundingStrategy;
    use std::collections::HashMap;
    use tempfile::tempdir;

    #[test]
    fn integration_bulk_price_update_writes_price_history() {
        let temporary_directory = tempdir().expect("temp dir");
        let database_path = temporary_directory.path().join("dokkan.sqlite");
        let backup_directory = temporary_directory.path().join("backups");
        let handle = DatabaseHandle::open_and_migrate(&database_path, &backup_directory)
            .expect("open db");

        let category = create_category(&handle, "Switches").expect("create category");
        let product = save_product(
            &handle,
            ProductInput {
                id: None,
                category_id: Some(category.id.clone()),
                sku: Some("SW-10".to_string()),
                barcode: Some("62600001".to_string()),
                name: "Key Switch".to_string(),
                unit: "piece".to_string(),
                purchase_price: 80_000,
                selling_price: 100_000,
                stock_quantity: 25.0,
                minimum_stock_alert: 5.0,
                custom_attributes: HashMap::new(),
            },
        )
        .expect("create product");

        let result = apply_bulk_price_update(
            &handle,
            BulkPriceUpdateInput {
                category_id: Some(category.id),
                percentage_change: 15.0,
                rounding_strategy: PriceRoundingStrategy::Nearest5000,
                should_only_update_stale: false,
            },
        )
        .expect("bulk update");

        assert_eq!(result.updated_count, 1);

        let updated_products = list_products(&handle, false).expect("list products");
        assert_eq!(updated_products[0].selling_price, 115_000);

        let history = list_price_history(&handle, &product.id).expect("history");
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].previous_selling_price, 100_000);
        assert_eq!(history[0].new_selling_price, 115_000);
    }

    #[test]
    fn integration_rename_and_delete_category_detaches_products() {
        let temporary_directory = tempdir().expect("temp dir");
        let database_path = temporary_directory.path().join("dokkan.sqlite");
        let backup_directory = temporary_directory.path().join("backups");
        let handle = DatabaseHandle::open_and_migrate(&database_path, &backup_directory)
            .expect("open db");

        let created = create_category(&handle, "Cables").expect("create category");
        save_product(
            &handle,
            ProductInput {
                id: None,
                category_id: Some(created.id.clone()),
                sku: None,
                barcode: None,
                name: "Copper Wire".to_string(),
                unit: "meter".to_string(),
                purchase_price: 10_000,
                selling_price: 15_000,
                stock_quantity: 50.0,
                minimum_stock_alert: 5.0,
                custom_attributes: HashMap::new(),
            },
        )
        .expect("create product");

        let renamed = rename_category(
            &handle,
            RenameCategoryInput {
                category_id: created.id.clone(),
                name: "Wires and Cables".to_string(),
            },
        )
        .expect("rename category");
        assert_eq!(renamed.name, "Wires and Cables");

        let products_after_rename = list_products(&handle, false).expect("list products");
        assert_eq!(
            products_after_rename[0].category_name.as_deref(),
            Some("Wires and Cables")
        );

        delete_category(&handle, &created.id).expect("delete category");
        assert!(list_categories(&handle).expect("categories").is_empty());

        let products_after_delete = list_products(&handle, false).expect("list products");
        assert_eq!(products_after_delete.len(), 1);
        assert!(products_after_delete[0].category_id.is_none());
    }
}

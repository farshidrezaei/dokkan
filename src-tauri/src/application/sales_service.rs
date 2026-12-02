use crate::domain::error::ApplicationError;
use crate::domain::models::{
    CreateSaleInput, CreateSaleReturnInput, PagedResult, SaleRecord, SaleReturnRecord,
};
use crate::domain::validation::{
    validate_required_text, validate_sale_input, validate_sale_return_input,
};
use crate::infrastructure::{database::DatabaseHandle, sales_repository};

pub fn create_sale(
    database_handle: &DatabaseHandle,
    input: CreateSaleInput,
) -> Result<SaleRecord, ApplicationError> {
    validate_sale_input(&input)?;
    sales_repository::create_sale(database_handle, &input)
}

pub fn void_sale(
    database_handle: &DatabaseHandle,
    sale_id: &str,
) -> Result<SaleRecord, ApplicationError> {
    validate_required_text(sale_id, 1, 80)?;
    sales_repository::void_sale(database_handle, sale_id)
}

pub fn list_recent_sales(
    database_handle: &DatabaseHandle,
    limit: Option<usize>,
) -> Result<Vec<SaleRecord>, ApplicationError> {
    sales_repository::list_recent_sales(database_handle, None, limit.unwrap_or(50).min(200))
}

pub fn search_sales(
    database_handle: &DatabaseHandle,
    search_query: Option<String>,
    limit: Option<usize>,
    offset: Option<usize>,
) -> Result<PagedResult<SaleRecord>, ApplicationError> {
    sales_repository::search_sales(
        database_handle,
        search_query.as_deref(),
        limit.unwrap_or(30).min(100),
        offset.unwrap_or(0),
    )
}

pub fn create_sale_return(
    database_handle: &DatabaseHandle,
    input: CreateSaleReturnInput,
) -> Result<SaleReturnRecord, ApplicationError> {
    validate_sale_return_input(&input)?;
    sales_repository::create_sale_return(database_handle, &input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::{customer_service, inventory_service};
    use crate::domain::models::{CustomerInput, PaymentMethod, ProductInput, SaleItemInput, SaleStatus};
    use std::collections::HashMap;
    use tempfile::tempdir;

    #[test]
    fn integration_sale_decrements_stock_updates_credit_and_void_restores() {
        let temporary_directory = tempdir().expect("temp dir");
        let database_path = temporary_directory.path().join("dokkan.sqlite");
        let backup_directory = temporary_directory.path().join("backups");
        let handle = DatabaseHandle::open_and_migrate(&database_path, &backup_directory)
            .expect("open db");

        let product = inventory_service::save_product(
            &handle,
            ProductInput {
                id: None,
                category_id: None,
                sku: None,
                barcode: None,
                name: "Cable 2x1.5".to_string(),
                unit: "meter".to_string(),
                purchase_price: 20_000,
                selling_price: 30_000,
                stock_quantity: 10.0,
                minimum_stock_alert: 2.0,
                custom_attributes: HashMap::new(),
            },
        )
        .expect("create product");

        let customer = customer_service::save_customer(
            &handle,
            CustomerInput {
                id: None,
                full_name: "Reza Karimi".to_string(),
                phone_number: "09120001122".to_string(),
                secondary_phone: None,
                notes: None,
            },
        )
        .expect("create customer");

        let sale = create_sale(
            &handle,
            CreateSaleInput {
                customer_id: Some(customer.id.clone()),
                items: vec![SaleItemInput {
                    product_id: product.id.clone(),
                    quantity: 3.0,
                    unit_selling_price: 30_000,
                }],
                discount_amount: 10_000,
                paid_amount: 30_000,
                payment_method: PaymentMethod::CreditLedger,
                cash_paid_amount: None,
                card_paid_amount: None,
                notes: None,
            },
        )
        .expect("create sale");

        assert_eq!(sale.total_amount, 80_000);
        let products_after_sale = inventory_service::list_products(&handle, false).expect("list");
        assert!((products_after_sale[0].stock_quantity - 7.0).abs() < f64::EPSILON);

        let customers_after_sale = customer_service::list_customers(&handle, false).expect("cust");
        assert_eq!(customers_after_sale[0].balance, 50_000);

        let voided = void_sale(&handle, &sale.id).expect("void sale");
        assert_eq!(voided.status, SaleStatus::Voided);

        let products_after_void = inventory_service::list_products(&handle, false).expect("list");
        assert!((products_after_void[0].stock_quantity - 10.0).abs() < f64::EPSILON);

        let customers_after_void = customer_service::list_customers(&handle, false).expect("cust");
        assert_eq!(customers_after_void[0].balance, 0);
    }
}

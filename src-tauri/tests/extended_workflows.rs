use dokkan_lib::application::{
    customer_service, inventory_service, reports_service, sales_service,
};
use dokkan_lib::domain::models::{
    CreatePurchaseInvoiceInput, CreateSaleInput, CreateSaleReturnInput, CustomerInput,
    ExpenseInput, PaymentMethod, ProductInput, PurchaseInvoiceItemInput, SaleItemInput,
    SaleReturnItemInput, UpdateExpenseInput,
};
use dokkan_lib::infrastructure::database::DatabaseHandle;
use std::collections::HashMap;
use tempfile::tempdir;

#[test]
fn integration_purchase_invoice_partial_return_insights_and_customer_delete() {
    let temporary_directory = tempdir().expect("temp dir");
    let database_path = temporary_directory.path().join("dokkan.sqlite");
    let backup_directory = temporary_directory.path().join("backups");
    let handle =
        DatabaseHandle::open_and_migrate(&database_path, &backup_directory).expect("open db");

    let product = inventory_service::save_product(
        &handle,
        ProductInput {
            id: None,
            category_id: None,
            sku: None,
            barcode: None,
            name: "LED Bulb 12W".to_string(),
            unit: "pcs".to_string(),
            purchase_price: 40_000,
            selling_price: 60_000,
            stock_quantity: 5.0,
            minimum_stock_alert: 2.0,
            custom_attributes: HashMap::new(),
        },
    )
    .expect("create product");

    let purchase = inventory_service::create_purchase_invoice(
        &handle,
        CreatePurchaseInvoiceInput {
            supplier_name: "Noor Electric".to_string(),
            items: vec![PurchaseInvoiceItemInput {
                product_id: product.id.clone(),
                quantity: 10.0,
                unit_purchase_price: 45_000,
            }],
            notes: Some("Batch 1".to_string()),
        },
    )
    .expect("create purchase invoice");
    assert_eq!(purchase.total_amount, 450_000);

    let customer = customer_service::save_customer(
        &handle,
        CustomerInput {
            id: None,
            full_name: "Saeed Ahmadi".to_string(),
            phone_number: "09121112233".to_string(),
            secondary_phone: None,
            notes: None,
        },
    )
    .expect("create customer");

    let sale = sales_service::create_sale(
        &handle,
        CreateSaleInput {
            customer_id: Some(customer.id.clone()),
            items: vec![SaleItemInput {
                product_id: product.id.clone(),
                quantity: 4.0,
                unit_selling_price: 60_000,
            }],
            discount_amount: 0,
            paid_amount: 100_000,
            payment_method: PaymentMethod::CreditLedger,
            cash_paid_amount: None,
            card_paid_amount: None,
            notes: None,
        },
    )
    .expect("create sale");

    let return_record = sales_service::create_sale_return(
        &handle,
        CreateSaleReturnInput {
            sale_id: sale.id.clone(),
            items: vec![SaleReturnItemInput {
                sale_item_id: sale.items[0].id.clone(),
                quantity: 1.0,
            }],
            notes: Some("Defective piece".to_string()),
        },
    )
    .expect("partial return");
    assert_eq!(return_record.total_refund_amount, 60_000);

    let movements =
        inventory_service::list_stock_movements(&handle, &product.id, Some(20)).expect("movements");
    assert!(movements.len() >= 4);

    let valuation = reports_service::get_inventory_valuation(&handle).expect("valuation");
    assert_eq!(valuation.total_products_count, 1);
    assert!((valuation.total_stock_units - 12.0).abs() < f64::EPSILON);

    let top_selling =
        reports_service::list_top_selling_products(&handle, Some(5)).expect("top selling");
    assert_eq!(top_selling.len(), 1);

    let expense = reports_service::create_expense(
        &handle,
        ExpenseInput {
            category: "Rent".to_string(),
            title: "Shop Rent".to_string(),
            amount: 500_000,
            notes: None,
            expense_date: "2026-12-02".to_string(),
        },
    )
    .expect("create expense");

    let updated_expense = reports_service::update_expense(
        &handle,
        UpdateExpenseInput {
            id: expense.id,
            category: "Rent".to_string(),
            title: "Shop Rent Updated".to_string(),
            amount: 550_000,
            notes: Some("Adjusted".to_string()),
            expense_date: "2026-12-02".to_string(),
        },
    )
    .expect("update expense");
    assert_eq!(updated_expense.amount, 550_000);

    customer_service::permanently_delete_customer(&handle, &customer.id)
        .expect("permanently delete customer");
    assert!(customer_service::list_customers(&handle, true)
        .expect("list customers")
        .is_empty());
}

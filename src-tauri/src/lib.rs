pub mod application;
pub mod commands;
pub mod configuration;
pub mod domain;
pub mod events;
pub mod infrastructure;
pub mod services;

use crate::configuration::ApplicationPaths;
use crate::infrastructure::database::DatabaseHandle;
use tauri::Manager;

pub fn run() {
    let builder_result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|application| {
            let data_directory = application.path().app_data_dir()?;
            let paths = ApplicationPaths::from_data_directory(data_directory);
            let database_handle = DatabaseHandle::open_and_migrate(
                &paths.database_file_path,
                &paths.default_backup_directory,
            )?;
            application.manage(database_handle);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_application_health,
            commands::configuration_commands::get_bootstrap_state,
            commands::configuration_commands::complete_initial_setup,
            commands::configuration_commands::verify_owner_pin,
            commands::configuration_commands::update_shop_configuration,
            commands::configuration_commands::change_owner_pin,
            commands::inventory_commands::list_categories,
            commands::inventory_commands::create_category,
            commands::inventory_commands::rename_category,
            commands::inventory_commands::delete_category,
            commands::inventory_commands::list_products,
            commands::inventory_commands::search_products,
            commands::inventory_commands::find_product_by_barcode,
            commands::inventory_commands::save_product,
            commands::inventory_commands::set_product_archived,
            commands::inventory_commands::preview_bulk_price_update,
            commands::inventory_commands::apply_bulk_price_update,
            commands::inventory_commands::list_price_history,
            commands::inventory_commands::list_stock_movements,
            commands::inventory_commands::create_purchase_invoice,
            commands::inventory_commands::list_purchase_invoices,
            commands::customer_commands::list_customers,
            commands::customer_commands::search_customers,
            commands::customer_commands::find_customer_by_phone,
            commands::customer_commands::save_customer,
            commands::customer_commands::set_customer_archived,
            commands::customer_commands::adjust_customer_ledger,
            commands::customer_commands::get_customer_history,
            commands::customer_commands::permanently_delete_customer,
            commands::sales_commands::create_sale,
            commands::sales_commands::void_sale,
            commands::sales_commands::list_recent_sales,
            commands::sales_commands::search_sales,
            commands::sales_commands::create_sale_return,
            commands::repair_commands::list_repair_tickets,
            commands::repair_commands::search_repair_tickets,
            commands::repair_commands::save_repair_ticket,
            commands::repair_commands::update_repair_status,
            commands::repair_commands::complete_repair_delivery,
            commands::repair_commands::attach_repair_part,
            commands::repair_commands::remove_repair_part,
            commands::reports_commands::get_dashboard_summary,
            commands::reports_commands::get_cashflow_report,
            commands::reports_commands::create_expense,
            commands::reports_commands::update_expense,
            commands::reports_commands::delete_expense,
            commands::reports_commands::list_expenses,
            commands::reports_commands::get_inventory_valuation,
            commands::reports_commands::list_top_selling_products,
            commands::backup_commands::list_backup_records,
            commands::backup_commands::create_manual_backup,
            commands::backup_commands::restore_from_backup_file,
        ])
        .run(tauri::generate_context!());

    if let Err(error) = builder_result {
        eprintln!("Dokkan runtime exited with error: {error}");
        std::process::exit(1);
    }
}

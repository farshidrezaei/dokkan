use crate::domain::error::ApplicationError;
use crate::domain::models::{
    PagedResult, RepairPartInput, RepairSearchFilter, RepairSettlementInput, RepairStatus,
    RepairTicketInput, RepairTicketRecord,
};
use crate::domain::validation::{
    validate_positive_quantity, validate_repair_settlement_input, validate_repair_ticket_input,
    validate_required_text,
};
use crate::infrastructure::{database::DatabaseHandle, repair_repository};

pub fn list_repair_tickets(
    database_handle: &DatabaseHandle,
) -> Result<Vec<RepairTicketRecord>, ApplicationError> {
    repair_repository::list_repair_tickets(database_handle, None)
}

pub fn search_repair_tickets(
    database_handle: &DatabaseHandle,
    filter: RepairSearchFilter,
) -> Result<PagedResult<RepairTicketRecord>, ApplicationError> {
    repair_repository::search_repair_tickets(database_handle, &filter)
}

pub fn save_repair_ticket(
    database_handle: &DatabaseHandle,
    input: RepairTicketInput,
) -> Result<RepairTicketRecord, ApplicationError> {
    validate_repair_ticket_input(&input)?;
    repair_repository::upsert_repair_ticket(database_handle, &input)
}

pub fn update_repair_status(
    database_handle: &DatabaseHandle,
    ticket_id: &str,
    next_status: RepairStatus,
) -> Result<RepairTicketRecord, ApplicationError> {
    validate_required_text(ticket_id, 1, 80)?;
    repair_repository::update_repair_status(database_handle, ticket_id, next_status)
}

pub fn complete_repair_delivery(
    database_handle: &DatabaseHandle,
    input: RepairSettlementInput,
) -> Result<RepairTicketRecord, ApplicationError> {
    validate_repair_settlement_input(&input)?;
    repair_repository::complete_repair_delivery(database_handle, &input)
}

pub fn attach_repair_part(
    database_handle: &DatabaseHandle,
    input: RepairPartInput,
) -> Result<RepairTicketRecord, ApplicationError> {
    validate_required_text(&input.repair_ticket_id, 1, 80)?;
    validate_required_text(&input.product_id, 1, 80)?;
    validate_positive_quantity(input.quantity)?;
    repair_repository::attach_repair_part(database_handle, &input)
}

pub fn remove_repair_part(
    database_handle: &DatabaseHandle,
    part_id: &str,
) -> Result<RepairTicketRecord, ApplicationError> {
    validate_required_text(part_id, 1, 80)?;
    repair_repository::remove_repair_part(database_handle, part_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::{customer_service, inventory_service};
    use crate::domain::models::{CustomerInput, ProductInput};
    use std::collections::HashMap;
    use tempfile::tempdir;

    #[test]
    fn integration_repair_ticket_consumes_and_restores_spare_part_stock() {
        let temporary_directory = tempdir().expect("temp dir");
        let database_path = temporary_directory.path().join("dokkan.sqlite");
        let backup_directory = temporary_directory.path().join("backups");
        let handle = DatabaseHandle::open_and_migrate(&database_path, &backup_directory)
            .expect("open db");

        let part_product = inventory_service::save_product(
            &handle,
            ProductInput {
                id: None,
                category_id: None,
                sku: None,
                barcode: None,
                name: "Capacitor 400V".to_string(),
                unit: "piece".to_string(),
                purchase_price: 40_000,
                selling_price: 70_000,
                stock_quantity: 5.0,
                minimum_stock_alert: 1.0,
                custom_attributes: HashMap::new(),
            },
        )
        .expect("create product");

        let customer = customer_service::save_customer(
            &handle,
            CustomerInput {
                id: None,
                full_name: "Ali Ahmadi".to_string(),
                phone_number: "09123334455".to_string(),
                secondary_phone: None,
                notes: None,
            },
        )
        .expect("create customer");

        let ticket = save_repair_ticket(
            &handle,
            RepairTicketInput {
                id: None,
                customer_id: customer.id,
                device_name: "Electric Drill".to_string(),
                device_serial: None,
                reported_issue: "Does not spin".to_string(),
                technician_notes: None,
                estimated_cost: 200_000,
                labor_fee: 120_000,
                deposit_paid: 50_000,
            },
        )
        .expect("create ticket");

        let with_part = attach_repair_part(
            &handle,
            RepairPartInput {
                repair_ticket_id: ticket.id.clone(),
                product_id: part_product.id.clone(),
                quantity: 2.0,
            },
        )
        .expect("attach part");

        assert_eq!(with_part.parts.len(), 1);
        assert_eq!(with_part.parts_total, 140_000);

        let stock_after_attach = inventory_service::list_products(&handle, false).expect("list");
        assert!((stock_after_attach[0].stock_quantity - 3.0).abs() < f64::EPSILON);

        let after_remove = remove_repair_part(&handle, &with_part.parts[0].id).expect("remove part");
        assert!(after_remove.parts.is_empty());

        let stock_after_remove = inventory_service::list_products(&handle, false).expect("list");
        assert!((stock_after_remove[0].stock_quantity - 5.0).abs() < f64::EPSILON);
    }

    #[test]
    fn integration_complete_repair_delivery_settles_and_posts_customer_credit() {
        let temporary_directory = tempdir().expect("temp dir");
        let database_path = temporary_directory.path().join("dokkan.sqlite");
        let backup_directory = temporary_directory.path().join("backups");
        let handle = DatabaseHandle::open_and_migrate(&database_path, &backup_directory)
            .expect("open db");

        let part_product = inventory_service::save_product(
            &handle,
            ProductInput {
                id: None,
                category_id: None,
                sku: None,
                barcode: None,
                name: "Motor Fan".to_string(),
                unit: "piece".to_string(),
                purchase_price: 40_000,
                selling_price: 70_000,
                stock_quantity: 5.0,
                minimum_stock_alert: 1.0,
                custom_attributes: HashMap::new(),
            },
        )
        .expect("create product");

        let customer = customer_service::save_customer(
            &handle,
            CustomerInput {
                id: None,
                full_name: "Reza Moradi".to_string(),
                phone_number: "09124445566".to_string(),
                secondary_phone: None,
                notes: None,
            },
        )
        .expect("create customer");

        let ticket = save_repair_ticket(
            &handle,
            RepairTicketInput {
                id: None,
                customer_id: customer.id.clone(),
                device_name: "Blender".to_string(),
                device_serial: Some("BL-90".to_string()),
                reported_issue: "No power".to_string(),
                technician_notes: None,
                estimated_cost: 200_000,
                labor_fee: 100_000,
                deposit_paid: 50_000,
            },
        )
        .expect("create ticket");

        attach_repair_part(
            &handle,
            RepairPartInput {
                repair_ticket_id: ticket.id.clone(),
                product_id: part_product.id.clone(),
                quantity: 1.0,
            },
        )
        .expect("attach part");

        let delivered = complete_repair_delivery(
            &handle,
            RepairSettlementInput {
                ticket_id: ticket.id.clone(),
                labor_fee: 120_000,
                settlement_paid_amount: 100_000,
                payment_method: crate::domain::models::PaymentMethod::Cash,
                technician_notes: Some("Replaced fan".to_string()),
            },
        )
        .expect("deliver repair");

        assert_eq!(delivered.status, RepairStatus::Delivered);
        assert_eq!(delivered.labor_fee, 120_000);
        assert_eq!(delivered.settlement_paid_amount, 100_000);
        assert!(delivered.delivered_at.is_some());

        let history = customer_service::get_customer_history(&handle, &customer.id).expect("history");
        assert_eq!(history.customer.balance, 40_000);
        assert_eq!(history.ledger_entries[0].entry_kind, "repair_credit");

        let closed_error = update_repair_status(&handle, &ticket.id, RepairStatus::InRepair)
            .expect_err("closed ticket rejects status change");
        assert!(matches!(closed_error, ApplicationError::Conflict { .. }));
    }

    #[test]
    fn integration_cancelling_repair_restores_attached_part_stock() {
        let temporary_directory = tempdir().expect("temp dir");
        let database_path = temporary_directory.path().join("dokkan.sqlite");
        let backup_directory = temporary_directory.path().join("backups");
        let handle = DatabaseHandle::open_and_migrate(&database_path, &backup_directory)
            .expect("open db");

        let part_product = inventory_service::save_product(
            &handle,
            ProductInput {
                id: None,
                category_id: None,
                sku: None,
                barcode: None,
                name: "Thermal Fuse".to_string(),
                unit: "piece".to_string(),
                purchase_price: 20_000,
                selling_price: 35_000,
                stock_quantity: 5.0,
                minimum_stock_alert: 1.0,
                custom_attributes: HashMap::new(),
            },
        )
        .expect("create product");

        let customer = customer_service::save_customer(
            &handle,
            CustomerInput {
                id: None,
                full_name: "Hassan Karimi".to_string(),
                phone_number: "09127778899".to_string(),
                secondary_phone: None,
                notes: None,
            },
        )
        .expect("create customer");

        let ticket = save_repair_ticket(
            &handle,
            RepairTicketInput {
                id: None,
                customer_id: customer.id,
                device_name: "Toaster".to_string(),
                device_serial: None,
                reported_issue: "Broken element".to_string(),
                technician_notes: None,
                estimated_cost: 80_000,
                labor_fee: 40_000,
                deposit_paid: 0,
            },
        )
        .expect("create ticket");

        attach_repair_part(
            &handle,
            RepairPartInput {
                repair_ticket_id: ticket.id.clone(),
                product_id: part_product.id,
                quantity: 2.0,
            },
        )
        .expect("attach part");

        let cancelled =
            update_repair_status(&handle, &ticket.id, RepairStatus::Cancelled).expect("cancel");
        assert_eq!(cancelled.status, RepairStatus::Cancelled);
        assert!(cancelled.parts.is_empty());

        let stock_after_cancel = inventory_service::list_products(&handle, false).expect("list");
        assert!((stock_after_cancel[0].stock_quantity - 5.0).abs() < f64::EPSILON);
    }
}

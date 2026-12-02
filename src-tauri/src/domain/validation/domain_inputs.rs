use super::common::{
    validate_no_control_characters, validate_non_negative_amount, validate_non_negative_quantity,
    validate_optional_text, validate_phone_number, validate_positive_amount,
    validate_positive_quantity, validate_required_text, MAXIMUM_SHOP_NAME_LENGTH,
    MAXIMUM_TEXT_FIELD_LENGTH,
};
use crate::domain::error::ApplicationError;
use crate::domain::models::{
    CreatePurchaseInvoiceInput, CreateSaleInput, CreateSaleReturnInput, CustomerInput,
    CustomerLedgerAdjustmentInput, ExpenseInput, PaymentMethod, ProductInput,
    RepairSettlementInput, RepairTicketInput, UpdateExpenseInput,
};

pub fn validate_product_input(input: &ProductInput) -> Result<(), ApplicationError> {
    validate_required_text(&input.name, 1, MAXIMUM_SHOP_NAME_LENGTH)?;
    validate_required_text(&input.unit, 1, 40)?;
    validate_optional_text(input.sku.as_deref())?;
    validate_optional_text(input.barcode.as_deref())?;
    validate_non_negative_amount(input.purchase_price)?;
    validate_non_negative_amount(input.selling_price)?;
    validate_non_negative_quantity(input.stock_quantity)?;
    validate_non_negative_quantity(input.minimum_stock_alert)?;
    for (attribute_key, attribute_value) in &input.custom_attributes {
        validate_required_text(attribute_key, 1, 60)?;
        validate_no_control_characters(attribute_value)?;
    }
    Ok(())
}

pub fn validate_customer_input(input: &CustomerInput) -> Result<(), ApplicationError> {
    validate_required_text(&input.full_name, 2, MAXIMUM_SHOP_NAME_LENGTH)?;
    validate_phone_number(&input.phone_number)?;
    if let Some(secondary) = input.secondary_phone.as_deref() {
        if !secondary.trim().is_empty() {
            validate_phone_number(secondary)?;
        }
    }
    validate_optional_text(input.notes.as_deref())?;
    Ok(())
}

pub fn validate_customer_ledger_adjustment(
    input: &CustomerLedgerAdjustmentInput,
) -> Result<(), ApplicationError> {
    validate_required_text(&input.customer_id, 1, 80)?;
    validate_positive_amount(input.amount)?;
    validate_optional_text(input.notes.as_deref())?;
    if !matches!(input.entry_kind.as_str(), "payment" | "charge") {
        return Err(ApplicationError::InvalidInput {
            translation_key: "errors.validationFailure",
            details: None,
        });
    }
    Ok(())
}

pub fn validate_sale_input(input: &CreateSaleInput) -> Result<(), ApplicationError> {
    if input.items.is_empty() {
        return Err(ApplicationError::InvalidInput {
            translation_key: "validation.emptyCart",
            details: None,
        });
    }

    let mut subtotal_amount: i64 = 0;
    for item in &input.items {
        validate_required_text(&item.product_id, 1, 80)?;
        validate_positive_quantity(item.quantity)?;
        validate_non_negative_amount(item.unit_selling_price)?;
        let line_total = (item.quantity * (item.unit_selling_price as f64)).round() as i64;
        subtotal_amount = subtotal_amount.saturating_add(line_total);
    }

    validate_non_negative_amount(input.discount_amount)?;
    validate_non_negative_amount(input.paid_amount)?;
    if input.discount_amount > subtotal_amount {
        return Err(ApplicationError::InvalidInput {
            translation_key: "validation.discountExceedsTotal",
            details: None,
        });
    }

    let total_amount = subtotal_amount - input.discount_amount;
    if (input.payment_method == PaymentMethod::CreditLedger || input.paid_amount < total_amount)
        && input
            .customer_id
            .as_deref()
            .is_none_or(|value| value.trim().is_empty())
    {
        return Err(ApplicationError::InvalidInput {
            translation_key: "validation.customerRequiredForCredit",
            details: None,
        });
    }

    validate_optional_text(input.notes.as_deref())?;
    Ok(())
}

pub fn validate_repair_ticket_input(input: &RepairTicketInput) -> Result<(), ApplicationError> {
    validate_required_text(&input.customer_id, 1, 80)?;
    validate_required_text(&input.device_name, 2, MAXIMUM_SHOP_NAME_LENGTH)?;
    validate_optional_text(input.device_serial.as_deref())?;
    validate_required_text(&input.reported_issue, 2, MAXIMUM_TEXT_FIELD_LENGTH)?;
    validate_optional_text(input.technician_notes.as_deref())?;
    validate_non_negative_amount(input.estimated_cost)?;
    validate_non_negative_amount(input.labor_fee)?;
    validate_non_negative_amount(input.deposit_paid)?;
    Ok(())
}

pub fn validate_repair_settlement_input(
    input: &RepairSettlementInput,
) -> Result<(), ApplicationError> {
    validate_required_text(&input.ticket_id, 1, 80)?;
    validate_non_negative_amount(input.labor_fee)?;
    validate_non_negative_amount(input.settlement_paid_amount)?;
    validate_optional_text(input.technician_notes.as_deref())?;
    Ok(())
}

pub fn validate_expense_input(input: &ExpenseInput) -> Result<(), ApplicationError> {
    validate_required_text(&input.category, 1, 80)?;
    validate_required_text(&input.title, 2, MAXIMUM_SHOP_NAME_LENGTH)?;
    validate_positive_amount(input.amount)?;
    validate_optional_text(input.notes.as_deref())?;
    validate_required_text(&input.expense_date, 10, 32)?;
    Ok(())
}

pub fn validate_update_expense_input(input: &UpdateExpenseInput) -> Result<(), ApplicationError> {
    validate_required_text(&input.id, 1, 80)?;
    validate_required_text(&input.category, 1, 80)?;
    validate_required_text(&input.title, 2, MAXIMUM_SHOP_NAME_LENGTH)?;
    validate_positive_amount(input.amount)?;
    validate_optional_text(input.notes.as_deref())?;
    validate_required_text(&input.expense_date, 10, 32)?;
    Ok(())
}

pub fn validate_purchase_invoice_input(
    input: &CreatePurchaseInvoiceInput,
) -> Result<(), ApplicationError> {
    validate_required_text(&input.supplier_name, 2, MAXIMUM_SHOP_NAME_LENGTH)?;
    if input.items.is_empty() {
        return Err(ApplicationError::InvalidInput {
            translation_key: "validation.emptyCart",
            details: None,
        });
    }
    for item in &input.items {
        validate_required_text(&item.product_id, 1, 80)?;
        validate_positive_quantity(item.quantity)?;
        validate_non_negative_amount(item.unit_purchase_price)?;
    }
    validate_optional_text(input.notes.as_deref())?;
    Ok(())
}

pub fn validate_sale_return_input(input: &CreateSaleReturnInput) -> Result<(), ApplicationError> {
    validate_required_text(&input.sale_id, 1, 80)?;
    if input.items.is_empty() {
        return Err(ApplicationError::InvalidInput {
            translation_key: "validation.emptyCart",
            details: None,
        });
    }
    for item in &input.items {
        validate_required_text(&item.sale_item_id, 1, 80)?;
        validate_positive_quantity(item.quantity)?;
    }
    validate_optional_text(input.notes.as_deref())?;
    Ok(())
}

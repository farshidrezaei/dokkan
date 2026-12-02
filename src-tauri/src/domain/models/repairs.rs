use super::sales::PaymentMethod;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepairStatus {
    Received,
    Diagnosing,
    InRepair,
    ReadyForPickup,
    Delivered,
    Cancelled,
}

impl RepairStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Received => "received",
            Self::Diagnosing => "diagnosing",
            Self::InRepair => "in_repair",
            Self::ReadyForPickup => "ready_for_pickup",
            Self::Delivered => "delivered",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse_value(value: &str) -> Option<Self> {
        match value {
            "received" => Some(Self::Received),
            "diagnosing" => Some(Self::Diagnosing),
            "in_repair" => Some(Self::InRepair),
            "ready_for_pickup" => Some(Self::ReadyForPickup),
            "delivered" => Some(Self::Delivered),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairTicketInput {
    pub id: Option<String>,
    pub customer_id: String,
    pub device_name: String,
    pub device_serial: Option<String>,
    pub reported_issue: String,
    pub technician_notes: Option<String>,
    pub estimated_cost: i64,
    pub labor_fee: i64,
    pub deposit_paid: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairPartInput {
    pub repair_ticket_id: String,
    pub product_id: String,
    pub quantity: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairSettlementInput {
    pub ticket_id: String,
    pub labor_fee: i64,
    pub settlement_paid_amount: i64,
    pub payment_method: PaymentMethod,
    pub technician_notes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairPartRecord {
    pub id: String,
    pub repair_ticket_id: String,
    pub product_id: String,
    pub product_name_snapshot: String,
    pub quantity: f64,
    pub unit_purchase_price: i64,
    pub unit_selling_price: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairTicketRecord {
    pub id: String,
    pub ticket_number: i64,
    pub customer_id: String,
    pub customer_name: String,
    pub customer_phone: String,
    pub device_name: String,
    pub device_serial: Option<String>,
    pub reported_issue: String,
    pub technician_notes: Option<String>,
    pub status: RepairStatus,
    pub estimated_cost: i64,
    pub labor_fee: i64,
    pub deposit_paid: i64,
    pub settlement_paid_amount: i64,
    pub parts_total: i64,
    pub received_at: String,
    pub completed_at: Option<String>,
    pub delivered_at: Option<String>,
    pub updated_at: String,
    pub parts: Vec<RepairPartRecord>,
}

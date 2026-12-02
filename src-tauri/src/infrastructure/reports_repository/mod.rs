pub mod cashflow;
pub mod expenses;
pub mod insights;

pub use cashflow::*;
pub use expenses::*;
pub use insights::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::{customer_service, repair_service};
    use crate::domain::jalali::{
        format_jalali_month_year, format_jalali_short_day_month, local_today_naive_date,
    };
    use crate::domain::models::{CashflowPeriod, CustomerInput, RepairTicketInput};
    use crate::infrastructure::database::DatabaseHandle;
    use tempfile::tempdir;

    #[test]
    fn integration_cashflow_includes_active_repair_deposits_and_readable_jalali_labels() {
        let temporary_directory = tempdir().expect("temp dir");
        let database_path = temporary_directory.path().join("dokkan.sqlite");
        let backup_directory = temporary_directory.path().join("backups");
        let handle = DatabaseHandle::open_and_migrate(&database_path, &backup_directory)
            .expect("open db");

        let customer = customer_service::save_customer(
            &handle,
            CustomerInput {
                id: None,
                full_name: "Omid Tehrani".to_string(),
                phone_number: "09128889900".to_string(),
                secondary_phone: None,
                notes: None,
            },
        )
        .expect("create customer");

        repair_service::save_repair_ticket(
            &handle,
            RepairTicketInput {
                id: None,
                customer_id: customer.id,
                device_name: "Mixer".to_string(),
                device_serial: None,
                reported_issue: "Gear slip".to_string(),
                technician_notes: None,
                estimated_cost: 150_000,
                labor_fee: 100_000,
                deposit_paid: 60_000,
            },
        )
        .expect("create repair");

        let daily_report =
            build_cashflow_report(&handle, CashflowPeriod::Daily, None, None).expect("daily report");
        assert_eq!(daily_report.total_repair_income, 60_000);
        assert_eq!(
            daily_report.series[0].label,
            format_jalali_short_day_month(local_today_naive_date())
        );

        let monthly_report =
            build_cashflow_report(&handle, CashflowPeriod::Monthly, None, None)
                .expect("monthly report");
        assert_eq!(
            monthly_report.series[0].label,
            format_jalali_month_year(local_today_naive_date())
        );
    }
}

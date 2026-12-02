use crate::domain::error::ApplicationError;
use crate::domain::jalali::{
    compute_jalali_week_number, convert_gregorian_to_jalali, format_jalali_date_slug,
    format_jalali_month_year, format_jalali_short_day_month, local_today_naive_date,
    parse_timestamp_to_local_date,
};
use crate::domain::models::{
    CashflowPeriod, CashflowReport, CashflowSeriesPoint, DashboardSummary, ExpenseInput,
    ExpenseRecord, RepairStatus, SaleStatus,
};
use crate::infrastructure::database::DatabaseHandle;
use crate::infrastructure::inventory_repository::compute_is_price_stale;
use chrono::{Duration, NaiveDate, Utc};
use rusqlite::params;
use std::collections::BTreeMap;
use uuid::Uuid;

pub fn create_expense(
    database_handle: &DatabaseHandle,
    input: &ExpenseInput,
) -> Result<ExpenseRecord, ApplicationError> {
    let identifier = Uuid::new_v4().to_string();
    let timestamp = Utc::now().to_rfc3339();
    let notes = input
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);

    database_handle.with_connection(|connection| {
        connection.execute(
            "INSERT INTO expenses (id, category, title, amount, notes, expense_date, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                identifier,
                input.category.trim(),
                input.title.trim(),
                input.amount,
                notes,
                input.expense_date.trim(),
                timestamp
            ],
        )?;
        Ok(())
    })?;

    Ok(ExpenseRecord {
        id: identifier,
        category: input.category.trim().to_string(),
        title: input.title.trim().to_string(),
        amount: input.amount,
        notes,
        expense_date: input.expense_date.trim().to_string(),
        created_at: timestamp,
    })
}

pub fn delete_expense(
    database_handle: &DatabaseHandle,
    expense_id: &str,
) -> Result<(), ApplicationError> {
    database_handle.with_connection(|connection| {
        let deleted = connection.execute("DELETE FROM expenses WHERE id = ?1", params![expense_id])?;
        if deleted == 0 {
            return Err(ApplicationError::NotFound(expense_id.to_string()));
        }
        Ok(())
    })
}

pub fn list_expenses(
    database_handle: &DatabaseHandle,
    limit: usize,
) -> Result<Vec<ExpenseRecord>, ApplicationError> {
    database_handle.with_connection(|connection| {
        let mut statement = connection.prepare(
            "SELECT id, category, title, amount, notes, expense_date, created_at
             FROM expenses
             ORDER BY expense_date DESC, created_at DESC
             LIMIT ?1",
        )?;
        let rows = statement.query_map(params![limit as i64], |row| {
            Ok(ExpenseRecord {
                id: row.get(0)?,
                category: row.get(1)?,
                title: row.get(2)?,
                amount: row.get(3)?,
                notes: row.get(4)?,
                expense_date: row.get(5)?,
                created_at: row.get(6)?,
            })
        })?;
        let mut expenses = Vec::new();
        for row_result in rows {
            expenses.push(row_result?);
        }
        Ok(expenses)
    })
}

pub fn compute_dashboard_summary(
    database_handle: &DatabaseHandle,
    stale_price_threshold_days: i64,
    current_jalali_week_key: &str,
) -> Result<DashboardSummary, ApplicationError> {
    let today_date = local_today_naive_date();

    database_handle.with_connection(|connection| {
        let mut sales_statement =
            connection.prepare("SELECT total_amount, created_at FROM sales WHERE status = ?1")?;
        let sales_rows = sales_statement.query_map(
            params![SaleStatus::Completed.as_str()],
            |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)),
        )?;
        let mut today_sales_total = 0i64;
        for row_result in sales_rows {
            let (total_amount, created_at) = row_result?;
            if parse_timestamp_to_local_date(&created_at) == Some(today_date) {
                today_sales_total += total_amount;
            }
        }

        let mut expenses_statement =
            connection.prepare("SELECT amount, expense_date FROM expenses")?;
        let expense_rows = expenses_statement
            .query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)))?;
        let mut today_expenses_total = 0i64;
        for row_result in expense_rows {
            let (amount, expense_date) = row_result?;
            if parse_timestamp_to_local_date(&expense_date) == Some(today_date) {
                today_expenses_total += amount;
            }
        }

        let ready_repairs_count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM repair_tickets WHERE status = ?1",
            params![RepairStatus::ReadyForPickup.as_str()],
            |row| row.get(0),
        )?;

        let low_stock_count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM products WHERE is_archived = 0 AND stock_quantity <= minimum_stock_alert",
            [],
            |row| row.get(0),
        )?;

        let mut price_statement = connection.prepare(
            "SELECT price_updated_at FROM products WHERE is_archived = 0",
        )?;
        let date_rows = price_statement.query_map([], |row| row.get::<_, String>(0))?;
        let mut stale_prices_count = 0usize;
        for row_result in date_rows {
            if compute_is_price_stale(&row_result?, stale_price_threshold_days) {
                stale_prices_count += 1;
            }
        }

        let weekly_backup_count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM backup_records WHERE jalali_week_key = ?1",
            params![current_jalali_week_key],
            |row| row.get(0),
        )?;

        Ok(DashboardSummary {
            today_sales_total,
            today_expenses_total,
            ready_repairs_count: ready_repairs_count.max(0) as usize,
            stale_prices_count,
            low_stock_count: low_stock_count.max(0) as usize,
            is_weekly_backup_healthy: weekly_backup_count > 0,
        })
    })
}

fn bucket_key_and_label(date: NaiveDate, period: CashflowPeriod) -> (String, String) {
    let jalali = convert_gregorian_to_jalali(date);
    match period {
        CashflowPeriod::Daily => (
            format_jalali_date_slug(date),
            format_jalali_short_day_month(date),
        ),
        CashflowPeriod::Weekly => {
            let week_number = compute_jalali_week_number(jalali);
            (
                format!("{:04}-W{:02}", jalali.year, week_number),
                format!("هفته {week_number}"),
            )
        }
        CashflowPeriod::Monthly => (
            format!("{:04}-{:02}", jalali.year, jalali.month),
            format_jalali_month_year(date),
        ),
    }
}

pub fn build_cashflow_report(
    database_handle: &DatabaseHandle,
    period: CashflowPeriod,
) -> Result<CashflowReport, ApplicationError> {
    let lookback_days = match period {
        CashflowPeriod::Daily => 14,
        CashflowPeriod::Weekly => 84,
        CashflowPeriod::Monthly => 365,
    };
    let cutoff_date = local_today_naive_date() - Duration::days(lookback_days);

    database_handle.with_connection(|connection| {
        let mut buckets: BTreeMap<String, (String, i64, i64)> = BTreeMap::new();
        let mut total_sales_income: i64 = 0;
        let mut total_repair_income: i64 = 0;
        let mut total_expenses: i64 = 0;
        let mut total_cost_of_goods: i64 = 0;

        let mut sales_statement = connection.prepare(
            "SELECT s.id, s.total_amount, s.created_at,
                    COALESCE((SELECT SUM(CAST(ROUND(si.quantity * si.unit_purchase_price) AS INTEGER))
                              FROM sale_items si WHERE si.sale_id = s.id), 0)
             FROM sales s
             WHERE s.status = ?1",
        )?;
        let sales_rows = sales_statement.query_map(params![SaleStatus::Completed.as_str()], |row| {
            Ok((
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
            ))
        })?;
        for row_result in sales_rows {
            let (total_amount, created_at, cost_of_goods) = row_result?;
            if let Some(date) = parse_timestamp_to_local_date(&created_at) {
                if date >= cutoff_date {
                    total_sales_income += total_amount;
                    total_cost_of_goods += cost_of_goods;
                    let (sort_key, display_label) = bucket_key_and_label(date, period);
                    let entry = buckets.entry(sort_key).or_insert((display_label, 0, 0));
                    entry.1 += total_amount;
                }
            }
        }

        let mut repair_statement = connection.prepare(
            "SELECT r.labor_fee, r.delivered_at,
                    COALESCE((SELECT SUM(CAST(ROUND(rp.quantity * rp.unit_selling_price) AS INTEGER))
                              FROM repair_parts rp WHERE rp.repair_ticket_id = r.id), 0),
                    COALESCE((SELECT SUM(CAST(ROUND(rp.quantity * rp.unit_purchase_price) AS INTEGER))
                              FROM repair_parts rp WHERE rp.repair_ticket_id = r.id), 0)
             FROM repair_tickets r
             WHERE r.status = ?1 AND r.delivered_at IS NOT NULL",
        )?;
        let repair_rows = repair_statement.query_map(
            params![RepairStatus::Delivered.as_str()],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                ))
            },
        )?;
        for row_result in repair_rows {
            let (labor_fee, delivered_at, parts_selling, parts_cost) = row_result?;
            if let Some(date) = parse_timestamp_to_local_date(&delivered_at) {
                if date >= cutoff_date {
                    let revenue = labor_fee + parts_selling;
                    total_repair_income += revenue;
                    total_cost_of_goods += parts_cost;
                    let (sort_key, display_label) = bucket_key_and_label(date, period);
                    let entry = buckets.entry(sort_key).or_insert((display_label, 0, 0));
                    entry.1 += revenue;
                }
            }
        }

        let mut deposit_statement = connection.prepare(
            "SELECT deposit_paid, received_at
             FROM repair_tickets
             WHERE deposit_paid > 0 AND status NOT IN (?1, ?2)",
        )?;
        let deposit_rows = deposit_statement.query_map(
            params![
                RepairStatus::Delivered.as_str(),
                RepairStatus::Cancelled.as_str()
            ],
            |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)),
        )?;
        for row_result in deposit_rows {
            let (deposit_paid, received_at) = row_result?;
            if let Some(date) = parse_timestamp_to_local_date(&received_at) {
                if date >= cutoff_date {
                    total_repair_income += deposit_paid;
                    let (sort_key, display_label) = bucket_key_and_label(date, period);
                    let entry = buckets.entry(sort_key).or_insert((display_label, 0, 0));
                    entry.1 += deposit_paid;
                }
            }
        }

        let mut expense_statement =
            connection.prepare("SELECT amount, expense_date FROM expenses")?;
        let expense_rows = expense_statement.query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?;
        for row_result in expense_rows {
            let (amount, expense_date) = row_result?;
            if let Some(date) = parse_timestamp_to_local_date(&expense_date) {
                if date >= cutoff_date {
                    total_expenses += amount;
                    let (sort_key, display_label) = bucket_key_and_label(date, period);
                    let entry = buckets.entry(sort_key).or_insert((display_label, 0, 0));
                    entry.2 += amount;
                }
            }
        }

        let series = buckets
            .into_values()
            .map(|(label, income_amount, expense_amount)| CashflowSeriesPoint {
                label,
                income_amount,
                expense_amount,
            })
            .collect();

        let total_income = total_sales_income + total_repair_income;
        let estimated_gross_profit = total_income - total_cost_of_goods;
        let net_cashflow = total_income - total_expenses;

        Ok(CashflowReport {
            total_sales_income,
            total_repair_income,
            total_expenses,
            estimated_gross_profit,
            net_cashflow,
            series,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::{customer_service, repair_service};
    use crate::domain::jalali::{format_jalali_month_year, format_jalali_short_day_month};
    use crate::domain::models::{CustomerInput, RepairTicketInput};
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
            build_cashflow_report(&handle, CashflowPeriod::Daily).expect("daily report");
        assert_eq!(daily_report.total_repair_income, 60_000);
        assert_eq!(
            daily_report.series[0].label,
            format_jalali_short_day_month(local_today_naive_date())
        );

        let monthly_report =
            build_cashflow_report(&handle, CashflowPeriod::Monthly).expect("monthly report");
        assert_eq!(
            monthly_report.series[0].label,
            format_jalali_month_year(local_today_naive_date())
        );
    }
}

use crate::domain::error::ApplicationError;
use crate::domain::jalali::{
    compute_jalali_week_number, convert_gregorian_to_jalali, format_jalali_date_slug,
    format_jalali_month_year, format_jalali_short_day_month, local_today_naive_date,
    parse_timestamp_to_local_date,
};
use crate::domain::models::{
    CashflowPeriod, CashflowReport, CashflowSeriesPoint, DashboardSummary, RepairStatus, SaleStatus,
};
use crate::infrastructure::database::DatabaseHandle;
use crate::infrastructure::inventory_repository::compute_is_price_stale;
use chrono::{Duration, NaiveDate};
use rusqlite::params;
use std::collections::BTreeMap;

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
        CashflowPeriod::Yearly => (format!("{:04}", jalali.year), format!("{}", jalali.year)),
    }
}

pub fn build_cashflow_report(
    database_handle: &DatabaseHandle,
    period: CashflowPeriod,
    start_date: Option<&str>,
    end_date: Option<&str>,
) -> Result<CashflowReport, ApplicationError> {
    let lookback_days = match period {
        CashflowPeriod::Daily => 14,
        CashflowPeriod::Weekly => 84,
        CashflowPeriod::Monthly => 365,
        CashflowPeriod::Yearly => 1825,
    };
    let today = local_today_naive_date();
    let parsed_start = start_date.and_then(parse_timestamp_to_local_date);
    let parsed_end = end_date.and_then(parse_timestamp_to_local_date);
    let cutoff_date = parsed_start.unwrap_or_else(|| today - Duration::days(lookback_days));
    let upper_date = parsed_end.unwrap_or(today);
    let is_in_range = |date: NaiveDate| date >= cutoff_date && date <= upper_date;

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
                if is_in_range(date) {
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
                if is_in_range(date) {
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
                if is_in_range(date) {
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
                if is_in_range(date) {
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

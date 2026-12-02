use crate::domain::error::ApplicationError;
use crate::domain::models::{ExpenseInput, ExpenseRecord, UpdateExpenseInput};
use crate::infrastructure::database::DatabaseHandle;
use chrono::Utc;
use rusqlite::params;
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

pub fn update_expense(
    database_handle: &DatabaseHandle,
    input: &UpdateExpenseInput,
) -> Result<ExpenseRecord, ApplicationError> {
    let notes = input
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);

    database_handle.with_connection(|connection| {
        let updated = connection.execute(
            "UPDATE expenses
             SET category = ?1, title = ?2, amount = ?3, notes = ?4, expense_date = ?5
             WHERE id = ?6",
            params![
                input.category.trim(),
                input.title.trim(),
                input.amount,
                notes,
                input.expense_date.trim(),
                input.id
            ],
        )?;
        if updated == 0 {
            return Err(ApplicationError::NotFound(input.id.clone()));
        }

        connection
            .query_row(
                "SELECT id, category, title, amount, notes, expense_date, created_at
                 FROM expenses WHERE id = ?1",
                params![input.id],
                |row| {
                    Ok(ExpenseRecord {
                        id: row.get(0)?,
                        category: row.get(1)?,
                        title: row.get(2)?,
                        amount: row.get(3)?,
                        notes: row.get(4)?,
                        expense_date: row.get(5)?,
                        created_at: row.get(6)?,
                    })
                },
            )
            .map_err(ApplicationError::from)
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

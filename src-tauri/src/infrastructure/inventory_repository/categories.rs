use crate::domain::error::ApplicationError;
use crate::domain::models::CategoryRecord;
use crate::infrastructure::database::DatabaseHandle;
use chrono::Utc;
use rusqlite::params;
use uuid::Uuid;

pub fn list_categories(
    database_handle: &DatabaseHandle,
) -> Result<Vec<CategoryRecord>, ApplicationError> {
    database_handle.with_connection(|connection| {
        let mut statement = connection.prepare(
            "SELECT id, name, sort_order, created_at
             FROM categories
             ORDER BY sort_order ASC, name ASC",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(CategoryRecord {
                id: row.get(0)?,
                name: row.get(1)?,
                sort_order: row.get(2)?,
                created_at: row.get(3)?,
            })
        })?;

        let mut categories = Vec::new();
        for row_result in rows {
            categories.push(row_result?);
        }
        Ok(categories)
    })
}

pub fn create_category(
    database_handle: &DatabaseHandle,
    name: &str,
) -> Result<CategoryRecord, ApplicationError> {
    let trimmed_name = name.trim();
    let identifier = Uuid::new_v4().to_string();
    let timestamp = Utc::now().to_rfc3339();

    database_handle.with_connection(|connection| {
        let duplicate_count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM categories WHERE LOWER(name) = LOWER(?1)",
            params![trimmed_name],
            |row| row.get(0),
        )?;
        if duplicate_count > 0 {
            return Err(ApplicationError::Conflict {
                translation_key: "errors.duplicateCategory",
            });
        }

        let next_sort_order: i64 = connection.query_row(
            "SELECT COALESCE(MAX(sort_order), 0) + 1 FROM categories",
            [],
            |row| row.get(0),
        )?;

        connection.execute(
            "INSERT INTO categories (id, name, sort_order, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![identifier, trimmed_name, next_sort_order, timestamp],
        )?;

        Ok(CategoryRecord {
            id: identifier,
            name: trimmed_name.to_string(),
            sort_order: next_sort_order,
            created_at: timestamp,
        })
    })
}

pub fn rename_category(
    database_handle: &DatabaseHandle,
    category_id: &str,
    name: &str,
) -> Result<CategoryRecord, ApplicationError> {
    let trimmed_name = name.trim();

    database_handle.with_connection(|connection| {
        let duplicate_count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM categories WHERE LOWER(name) = LOWER(?1) AND id != ?2",
            params![trimmed_name, category_id],
            |row| row.get(0),
        )?;
        if duplicate_count > 0 {
            return Err(ApplicationError::Conflict {
                translation_key: "errors.duplicateCategory",
            });
        }

        let updated_rows = connection.execute(
            "UPDATE categories SET name = ?1 WHERE id = ?2",
            params![trimmed_name, category_id],
        )?;
        if updated_rows == 0 {
            return Err(ApplicationError::NotFound(category_id.to_string()));
        }

        connection
            .query_row(
                "SELECT id, name, sort_order, created_at FROM categories WHERE id = ?1",
                params![category_id],
                |row| {
                    Ok(CategoryRecord {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        sort_order: row.get(2)?,
                        created_at: row.get(3)?,
                    })
                },
            )
            .map_err(ApplicationError::from)
    })
}

pub fn delete_category(
    database_handle: &DatabaseHandle,
    category_id: &str,
) -> Result<(), ApplicationError> {
    let timestamp = Utc::now().to_rfc3339();

    database_handle.with_transaction(|transaction| {
        transaction.execute(
            "UPDATE products SET category_id = NULL, updated_at = ?1 WHERE category_id = ?2",
            params![timestamp, category_id],
        )?;

        let deleted_rows =
            transaction.execute("DELETE FROM categories WHERE id = ?1", params![category_id])?;
        if deleted_rows == 0 {
            return Err(ApplicationError::NotFound(category_id.to_string()));
        }

        Ok(())
    })
}

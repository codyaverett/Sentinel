#[cfg(test)]
mod tests {
    use super::super::*;
    use sea_orm::DatabaseConnection;

    async fn setup_test_db() -> DatabaseConnection {
        // Use in-memory SQLite for testing
        connect("sqlite::memory:").await.unwrap()
    }

    #[tokio::test]
    async fn test_database_connection() {
        let db = setup_test_db().await;
        assert!(health_check(&db).await.is_ok());
    }

    #[tokio::test]
    async fn test_database_migration() {
        let db = setup_test_db().await;

        // Run migrations
        let result = migrate(&db).await;
        if let Err(e) = result {
            panic!("Migration failed with error: {:?}", e);
        }
    }

    #[tokio::test]
    async fn test_database_schema_tables_exist() {
        use sea_orm::{ConnectionTrait, Statement};

        let db = setup_test_db().await;
        migrate(&db).await.unwrap();

        // Verify key tables exist by querying them
        let tables = vec![
            "organizations",
            "users",
            "projects",
            "project_keys",
            "issues",
            "events",
            "event_users",
            "project_stats",
            "alert_rules",
            "organization_members",
        ];

        for table in tables {
            let query = format!("SELECT COUNT(*) FROM {}", table);
            let result = db.execute(Statement::from_string(
                db.get_database_backend(),
                query
            )).await;

            assert!(
                result.is_ok(),
                "Table '{}' should exist after migration",
                table
            );
        }
    }

    #[tokio::test]
    async fn test_database_default_data() {
        use sea_orm::{EntityTrait, PaginatorTrait};
        use crate::models::prelude::*;

        let db = setup_test_db().await;
        migrate(&db).await.unwrap();

        // Check that default organization exists
        let org_count = Organizations::find().count(&db).await.unwrap();
        assert_eq!(org_count, 1, "Should have 1 default organization");

        // Check that default project exists
        let project_count = Projects::find().count(&db).await.unwrap();
        assert_eq!(project_count, 1, "Should have 1 default project");

        // Check that default project key exists
        let key_count = ProjectKeys::find().count(&db).await.unwrap();
        assert_eq!(key_count, 1, "Should have 1 default project key");
    }
}

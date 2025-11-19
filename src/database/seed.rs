use sea_orm::{ActiveModelTrait, DatabaseConnection, Set};
use crate::database::DbResult;
use crate::models::*;

/// Seed the database with development data
pub async fn seed_development_data(db: &DatabaseConnection) -> DbResult<()> {
    tracing::info!("Seeding database with development data...");

    // Seed additional organizations
    seed_organizations(db).await?;

    // Seed test users
    seed_users(db).await?;

    // Seed additional projects
    seed_projects(db).await?;

    // Seed project keys
    seed_project_keys(db).await?;

    tracing::info!("Database seeding completed successfully");
    Ok(())
}

async fn seed_organizations(db: &DatabaseConnection) -> DbResult<()> {
    use organizations::ActiveModel;

    let orgs = vec![
        ("Acme Corporation", "acme"),
        ("Tech Startup Inc", "tech-startup"),
    ];

    for (name, slug) in orgs {
        let org = ActiveModel {
            name: Set(name.to_string()),
            slug: Set(slug.to_string()),
            ..Default::default()
        };

        match org.insert(db).await {
            Ok(_) => tracing::debug!("Created organization: {}", name),
            Err(e) => {
                // Ignore duplicate key errors
                if !e.to_string().contains("UNIQUE") {
                    return Err(e.into());
                }
            }
        }
    }

    Ok(())
}

async fn seed_users(db: &DatabaseConnection) -> DbResult<()> {
    use users::ActiveModel;

    // In a real application, passwords should be properly hashed
    let test_users = vec![
        ("admin@example.com", "Admin User", "$argon2id$v=19$m=19456,t=2,p=1$test"),
        ("dev@example.com", "Developer", "$argon2id$v=19$m=19456,t=2,p=1$test"),
        ("test@example.com", "Test User", "$argon2id$v=19$m=19456,t=2,p=1$test"),
    ];

    for (email, name, password_hash) in test_users {
        let user = ActiveModel {
            email: Set(email.to_string()),
            name: Set(Some(name.to_string())),
            password_hash: Set(password_hash.to_string()),
            is_active: Set(Some(true)),
            ..Default::default()
        };

        match user.insert(db).await {
            Ok(_) => tracing::debug!("Created user: {}", email),
            Err(e) => {
                if !e.to_string().contains("UNIQUE") {
                    return Err(e.into());
                }
            }
        }
    }

    Ok(())
}

async fn seed_projects(db: &DatabaseConnection) -> DbResult<()> {
    use projects::ActiveModel;

    let test_projects = vec![
        (1, "Frontend App", "frontend-app", Some("javascript")),
        (1, "Backend API", "backend-api", Some("rust")),
        (2, "Mobile App", "mobile-app", Some("react-native")),
    ];

    for (org_id, name, slug, platform) in test_projects {
        let project = ActiveModel {
            organization_id: Set(org_id),
            name: Set(name.to_string()),
            slug: Set(slug.to_string()),
            platform: Set(platform.map(String::from)),
            ..Default::default()
        };

        match project.insert(db).await {
            Ok(_) => tracing::debug!("Created project: {}", name),
            Err(e) => {
                if !e.to_string().contains("UNIQUE") {
                    return Err(e.into());
                }
            }
        }
    }

    Ok(())
}

async fn seed_project_keys(db: &DatabaseConnection) -> DbResult<()> {
    use project_keys::ActiveModel;

    let test_keys = vec![
        (2, "dev_public_key_001", Some("dev_secret_001"), "Frontend Dev Key"),
        (3, "dev_public_key_002", Some("dev_secret_002"), "Backend Dev Key"),
        (4, "dev_public_key_003", Some("dev_secret_003"), "Mobile Dev Key"),
    ];

    for (project_id, public_key, secret_key, name) in test_keys {
        let key = ActiveModel {
            project_id: Set(project_id),
            public_key: Set(public_key.to_string()),
            secret_key: Set(secret_key.map(String::from)),
            name: Set(Some(name.to_string())),
            is_active: Set(Some(true)),
            ..Default::default()
        };

        match key.insert(db).await {
            Ok(_) => tracing::debug!("Created project key: {}", name),
            Err(e) => {
                if !e.to_string().contains("UNIQUE") {
                    return Err(e.into());
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn setup_test_db() -> DatabaseConnection {
        use crate::database::{connect, migrate};
        let db = connect("sqlite::memory:").await.unwrap();
        migrate(&db).await.unwrap();
        db
    }

    #[tokio::test]
    async fn test_seed_development_data() {
        let db = setup_test_db().await;

        let result = seed_development_data(&db).await;
        assert!(result.is_ok(), "Seeding should succeed");
    }

    #[tokio::test]
    async fn test_seed_idempotent() {
        let db = setup_test_db().await;

        // Seed twice - should not fail on duplicate keys
        seed_development_data(&db).await.unwrap();
        let result = seed_development_data(&db).await;
        assert!(result.is_ok(), "Seeding should be idempotent");
    }
}

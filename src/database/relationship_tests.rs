#[cfg(test)]
mod tests {
    use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, Set, QueryFilter, ColumnTrait, PaginatorTrait};
    use crate::database::{connect, migrate};
    use crate::models::*;

    async fn setup_test_db() -> DatabaseConnection {
        let db = connect("sqlite::memory:").await.unwrap();
        migrate(&db).await.unwrap();
        db
    }

    #[tokio::test]
    async fn test_organization_to_projects_relationship() {
        let db = setup_test_db().await;

        // Get the default organization
        let org = organizations::Entity::find()
            .one(&db)
            .await
            .unwrap()
            .expect("Default organization should exist");

        // Get projects for this organization
        let projects = projects::Entity::find()
            .filter(projects::Column::OrganizationId.eq(org.id.unwrap()))
            .all(&db)
            .await
            .unwrap();

        assert!(!projects.is_empty(), "Organization should have at least one project");
    }

    #[tokio::test]
    async fn test_project_to_organization_belongs_to() {
        let db = setup_test_db().await;

        // Get the default project
        let project = projects::Entity::find()
            .one(&db)
            .await
            .unwrap()
            .expect("Default project should exist");

        // Verify organization_id is set
        assert!(project.organization_id > 0, "Project should belong to an organization");

        // Find the parent organization
        let org = organizations::Entity::find()
            .filter(organizations::Column::Id.eq(project.organization_id))
            .one(&db)
            .await
            .unwrap();

        assert!(org.is_some(), "Project's organization should exist");
    }

    #[tokio::test]
    async fn test_project_keys_relationship() {
        let db = setup_test_db().await;

        // Get the default project
        let project = projects::Entity::find()
            .one(&db)
            .await
            .unwrap()
            .expect("Default project should exist");

        // Get project keys
        let keys = project_keys::Entity::find()
            .filter(project_keys::Column::ProjectId.eq(project.id.unwrap()))
            .all(&db)
            .await
            .unwrap();

        assert!(!keys.is_empty(), "Project should have at least one key");
    }

    #[tokio::test]
    async fn test_cascade_delete_organization() {
        let db = setup_test_db().await;

        // Create a new organization
        let org = organizations::ActiveModel {
            name: Set("Test Org".to_string()),
            slug: Set("test-org-cascade".to_string()),
            ..Default::default()
        };
        let org = org.insert(&db).await.unwrap();

        // Create a project for this organization
        let project = projects::ActiveModel {
            organization_id: Set(org.id.unwrap()),
            name: Set("Test Project".to_string()),
            slug: Set("test-project-cascade".to_string()),
            ..Default::default()
        };
        let project = project.insert(&db).await.unwrap();

        // Verify project exists
        let project_count_before = projects::Entity::find()
            .filter(projects::Column::Id.eq(project.id.unwrap()))
            .count(&db)
            .await
            .unwrap();
        assert_eq!(project_count_before, 1);

        // Delete the organization
        let org_model = organizations::Entity::find_by_id(org.id.unwrap())
            .one(&db)
            .await
            .unwrap()
            .unwrap();

        let org_active: organizations::ActiveModel = org_model.into();
        org_active.delete(&db).await.unwrap();

        // Verify project was cascade deleted (SQLite should enforce this)
        let project_count_after = projects::Entity::find()
            .filter(projects::Column::Id.eq(project.id.unwrap()))
            .count(&db)
            .await
            .unwrap();

        assert_eq!(project_count_after, 0, "Project should be deleted when organization is deleted");
    }

    #[tokio::test]
    async fn test_cascade_delete_project() {
        let db = setup_test_db().await;

        // Create a new project
        let project = projects::ActiveModel {
            organization_id: Set(1),
            name: Set("Test Project Delete".to_string()),
            slug: Set("test-project-delete".to_string()),
            ..Default::default()
        };
        let project = project.insert(&db).await.unwrap();

        // Create a project key
        let key = project_keys::ActiveModel {
            project_id: Set(project.id.unwrap()),
            public_key: Set("test_key_cascade".to_string()),
            name: Set(Some("Test Key".to_string())),
            ..Default::default()
        };
        let key = key.insert(&db).await.unwrap();

        // Verify key exists
        let key_count_before = project_keys::Entity::find()
            .filter(project_keys::Column::Id.eq(key.id.unwrap()))
            .count(&db)
            .await
            .unwrap();
        assert_eq!(key_count_before, 1);

        // Delete the project
        let project_model = projects::Entity::find_by_id(project.id.unwrap())
            .one(&db)
            .await
            .unwrap()
            .unwrap();

        let project_active: projects::ActiveModel = project_model.into();
        project_active.delete(&db).await.unwrap();

        // Verify key was cascade deleted
        let key_count_after = project_keys::Entity::find()
            .filter(project_keys::Column::Id.eq(key.id.unwrap()))
            .count(&db)
            .await
            .unwrap();

        assert_eq!(key_count_after, 0, "Project key should be deleted when project is deleted");
    }

    #[tokio::test]
    async fn test_issue_to_events_relationship() {
        use chrono::Utc;

        let db = setup_test_db().await;

        // Create an issue
        let issue = issues::ActiveModel {
            project_id: Set(1),
            fingerprint: Set("test_fingerprint_123".to_string()),
            level: Set("error".to_string()),
            title: Set("Test Issue".to_string()),
            first_seen: Set(Utc::now().into()),
            last_seen: Set(Utc::now().into()),
            ..Default::default()
        };
        let issue = issue.insert(&db).await.unwrap();

        // Create events for this issue
        let event = events::ActiveModel {
            event_id: Set("evt_123".to_string()),
            issue_id: Set(Some(issue.id.unwrap())),
            project_id: Set(1),
            fingerprint: Set("test_fingerprint_123".to_string()),
            level: Set("error".to_string()),
            timestamp: Set(Utc::now().into()),
            received_at: Set(Utc::now().into()),
            ..Default::default()
        };
        event.insert(&db).await.unwrap();

        // Verify event is linked to issue
        let events = events::Entity::find()
            .filter(events::Column::IssueId.eq(issue.id.unwrap()))
            .all(&db)
            .await
            .unwrap();

        assert_eq!(events.len(), 1, "Issue should have one event");
    }

    #[tokio::test]
    async fn test_user_organization_membership() {
        let db = setup_test_db().await;

        // Create a user
        let user = users::ActiveModel {
            email: Set("member@example.com".to_string()),
            password_hash: Set("hash".to_string()),
            name: Set(Some("Member".to_string())),
            ..Default::default()
        };
        let user = user.insert(&db).await.unwrap();

        // Add user to organization
        let membership = organization_members::ActiveModel {
            organization_id: Set(1),
            user_id: Set(user.id.unwrap()),
            role: Set(Some("member".to_string())),
            ..Default::default()
        };
        membership.insert(&db).await.unwrap();

        // Verify membership exists
        let memberships = organization_members::Entity::find()
            .filter(organization_members::Column::UserId.eq(user.id.unwrap()))
            .all(&db)
            .await
            .unwrap();

        assert_eq!(memberships.len(), 1, "User should have one organization membership");
    }
}

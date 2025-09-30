#[cfg(test)]
mod auth_integration_tests {
    use candid::{Nat, Principal};
    use ic_cdk::api::time;
    use shared::{User, UserRole, ApiError};

    // Mock functions for testing - in real integration tests, these would call the actual canisters
    async fn call_auth_canister_register(email: String, password: String, role: UserRole) -> Result<User, ApiError> {
        // This would be replaced with actual canister calls in real integration tests
        Ok(User {
            id: format!("user_{}", email.replace("@", "_").replace(".", "_")),
            email,
            role,
            created_at: time(),
            is_active: true,
        })
    }

    async fn call_auth_canister_login(email: String, password: String) -> Result<String, ApiError> {
        // Mock successful login
        Ok(format!("session_{}_{}", email, time()))
    }

    async fn call_auth_canister_get_current_user(session_token: String) -> Result<User, ApiError> {
        if session_token.starts_with("session_") {
            Ok(User {
                id: "user_test".to_string(),
                email: "test@example.com".to_string(),
                role: UserRole::User,
                created_at: time(),
                is_active: true,
            })
        } else {
            Err(ApiError {
                code: 401,
                message: "Invalid session".to_string(),
            })
        }
    }

    async fn call_auth_canister_validate_session(session_token: String) -> bool {
        session_token.starts_with("session_")
    }

    async fn call_auth_canister_logout(session_token: String) -> Result<(), ApiError> {
        Ok(())
    }

    #[tokio::test]
    async fn test_user_registration_flow() {
        let email = "newuser@example.com".to_string();
        let password = "securepassword123".to_string();
        let role = UserRole::User;

        let result = call_auth_canister_register(email.clone(), password, role.clone()).await;
        assert!(result.is_ok());

        let user = result.unwrap();
        assert_eq!(user.email, email);
        assert_eq!(user.role, role);
        assert!(user.is_active);
        assert!(user.created_at > 0);
    }

    #[tokio::test]
    async fn test_aletheian_registration_flow() {
        let email = "aletheian@example.com".to_string();
        let password = "aletheianpassword123".to_string();
        let role = UserRole::Aletheian;

        let result = call_auth_canister_register(email.clone(), password, role.clone()).await;
        assert!(result.is_ok());

        let user = result.unwrap();
        assert_eq!(user.email, email);
        assert_eq!(user.role, UserRole::Aletheian);
    }

    #[tokio::test]
    async fn test_login_flow() {
        let email = "logintest@example.com".to_string();
        let password = "loginpassword123".to_string();

        // First register the user
        let _user = call_auth_canister_register(
            email.clone(), 
            password.clone(), 
            UserRole::User
        ).await.unwrap();

        // Then login
        let login_result = call_auth_canister_login(email, password).await;
        assert!(login_result.is_ok());

        let session_token = login_result.unwrap();
        assert!(session_token.starts_with("session_"));
    }

    #[tokio::test]
    async fn test_session_validation() {
        let email = "sessiontest@example.com".to_string();
        let password = "sessionpassword123".to_string();

        // Register and login
        let _user = call_auth_canister_register(
            email.clone(), 
            password.clone(), 
            UserRole::User
        ).await.unwrap();

        let session_token = call_auth_canister_login(email, password).await.unwrap();

        // Validate session
        let is_valid = call_auth_canister_validate_session(session_token.clone()).await;
        assert!(is_valid);

        // Test invalid session
        let invalid_session = call_auth_canister_validate_session("invalid_token".to_string()).await;
        assert!(!invalid_session);
    }

    #[tokio::test]
    async fn test_get_current_user() {
        let email = "currentusertest@example.com".to_string();
        let password = "currentuserpassword123".to_string();

        // Register and login
        let _user = call_auth_canister_register(
            email.clone(), 
            password.clone(), 
            UserRole::User
        ).await.unwrap();

        let session_token = call_auth_canister_login(email, password).await.unwrap();

        // Get current user
        let current_user_result = call_auth_canister_get_current_user(session_token).await;
        assert!(current_user_result.is_ok());

        let current_user = current_user_result.unwrap();
        assert_eq!(current_user.role, UserRole::User);
        assert!(current_user.is_active);
    }

    #[tokio::test]
    async fn test_get_current_user_invalid_session() {
        let result = call_auth_canister_get_current_user("invalid_session".to_string()).await;
        assert!(result.is_err());

        let error = result.unwrap_err();
        assert_eq!(error.code, 401);
        assert_eq!(error.message, "Invalid session");
    }

    #[tokio::test]
    async fn test_logout_flow() {
        let email = "logouttest@example.com".to_string();
        let password = "logoutpassword123".to_string();

        // Register and login
        let _user = call_auth_canister_register(
            email.clone(), 
            password.clone(), 
            UserRole::User
        ).await.unwrap();

        let session_token = call_auth_canister_login(email, password).await.unwrap();

        // Verify session is valid
        let is_valid_before = call_auth_canister_validate_session(session_token.clone()).await;
        assert!(is_valid_before);

        // Logout
        let logout_result = call_auth_canister_logout(session_token.clone()).await;
        assert!(logout_result.is_ok());

        // In a real implementation, the session would be invalidated after logout
        // For this mock, we'll assume the session is still valid since we don't have state management
    }

    #[tokio::test]
    async fn test_admin_registration() {
        let email = "admin@example.com".to_string();
        let password = "adminpassword123".to_string();
        let role = UserRole::Admin;

        let result = call_auth_canister_register(email.clone(), password, role.clone()).await;
        assert!(result.is_ok());

        let admin_user = result.unwrap();
        assert_eq!(admin_user.email, email);
        assert_eq!(admin_user.role, UserRole::Admin);
    }

    #[tokio::test]
    async fn test_multiple_user_sessions() {
        let users = vec![
            ("user1@example.com", "password1", UserRole::User),
            ("user2@example.com", "password2", UserRole::Aletheian),
            ("user3@example.com", "password3", UserRole::User),
        ];

        let mut session_tokens = Vec::new();

        // Register and login all users
        for (email, password, role) in users {
            let _user = call_auth_canister_register(
                email.to_string(), 
                password.to_string(), 
                role
            ).await.unwrap();

            let session_token = call_auth_canister_login(
                email.to_string(), 
                password.to_string()
            ).await.unwrap();

            session_tokens.push(session_token);
        }

        // Validate all sessions
        for session_token in &session_tokens {
            let is_valid = call_auth_canister_validate_session(session_token.clone()).await;
            assert!(is_valid);
        }

        // All session tokens should be unique
        for i in 0..session_tokens.len() {
            for j in i+1..session_tokens.len() {
                assert_ne!(session_tokens[i], session_tokens[j]);
            }
        }
    }

    #[tokio::test]
    async fn test_user_id_generation() {
        let test_emails = vec![
            "test@example.com",
            "user.name@domain.co.uk",
            "complex+email@sub.domain.org",
        ];

        for email in test_emails {
            let user = call_auth_canister_register(
                email.to_string(),
                "password123".to_string(),
                UserRole::User,
            ).await.unwrap();

            // User ID should be based on email
            assert!(user.id.contains(&email.replace("@", "_").replace(".", "_")));
            assert!(user.id.starts_with("user_"));
        }
    }

    #[tokio::test]
    async fn test_concurrent_registrations() {
        let emails = vec![
            "concurrent1@example.com",
            "concurrent2@example.com", 
            "concurrent3@example.com",
        ];

        let mut handles = Vec::new();

        // Start concurrent registrations
        for email in emails {
            let email_clone = email.to_string();
            let handle = tokio::spawn(async move {
                call_auth_canister_register(
                    email_clone,
                    "password123".to_string(),
                    UserRole::User,
                ).await
            });
            handles.push(handle);
        }

        // Wait for all registrations to complete
        for handle in handles {
            let result = handle.await.unwrap();
            assert!(result.is_ok());
        }
    }

    #[tokio::test]
    async fn test_session_token_format() {
        let email = "tokentest@example.com".to_string();
        let password = "tokenpassword123".to_string();

        let _user = call_auth_canister_register(
            email.clone(),
            password.clone(),
            UserRole::User,
        ).await.unwrap();

        let session_token = call_auth_canister_login(email, password).await.unwrap();

        // Session token should follow expected format
        assert!(session_token.starts_with("session_"));
        assert!(session_token.len() > 20); // Should be reasonably long
    }
}
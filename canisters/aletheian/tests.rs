#[cfg(test)]
mod tests {
    use super::*;
    use shared::AletheianRank;

    #[test]
    fn test_create_aletheian_profile() {
        let user_id = "user_123".to_string();
        let specializations = vec!["Health".to_string(), "Science".to_string()];

        let result = create_aletheian_profile(user_id.clone(), specializations.clone());
        assert!(result.is_ok());

        let profile = result.unwrap();
        assert_eq!(profile.user_id, user_id);
        assert_eq!(profile.specializations, specializations);
        assert_eq!(profile.reputation_score, 0.0);
        assert_eq!(profile.total_claims_processed, 0);
        assert_eq!(profile.accuracy_rate, 0.0);
        assert_eq!(profile.rank, AletheianRank::Novice);
        assert!(profile.badges.is_empty());
        assert_eq!(profile.warnings, 0);
        assert!(!profile.is_approved);
        assert!(profile.stripe_account_id.is_none());
    }

    #[test]
    fn test_create_duplicate_aletheian_profile() {
        let user_id = "user_duplicate".to_string();
        let specializations = vec!["Politics".to_string()];

        // Create first profile
        let result1 = create_aletheian_profile(user_id.clone(), specializations.clone());
        assert!(result1.is_ok());

        // Try to create duplicate profile
        let result2 = create_aletheian_profile(user_id, specializations);
        assert!(result2.is_err());

        let error = result2.unwrap_err();
        assert_eq!(error.code, 409);
        assert_eq!(error.message, "Aletheian profile already exists");
    }

    #[test]
    fn test_get_aletheian_profile() {
        let user_id = "user_get_test".to_string();
        let specializations = vec!["Technology".to_string()];

        // Create profile
        let created_profile = create_aletheian_profile(user_id.clone(), specializations).unwrap();

        // Retrieve profile
        let result = get_aletheian_profile(user_id);
        assert!(result.is_ok());

        let retrieved_profile = result.unwrap();
        assert_eq!(retrieved_profile.user_id, created_profile.user_id);
        assert_eq!(retrieved_profile.specializations, created_profile.specializations);
        assert_eq!(retrieved_profile.rank, AletheianRank::Novice);
    }

    #[test]
    fn test_get_nonexistent_aletheian_profile() {
        let result = get_aletheian_profile("nonexistent_user".to_string());
        assert!(result.is_err());

        let error = result.unwrap_err();
        assert_eq!(error.code, 404);
        assert_eq!(error.message, "Aletheian profile not found");
    }

    #[test]
    fn test_update_aletheian_profile() {
        let user_id = "user_update_test".to_string();
        let initial_specializations = vec!["Health".to_string()];

        // Create profile
        let mut profile = create_aletheian_profile(user_id.clone(), initial_specializations).unwrap();

        // Update profile
        profile.specializations = vec!["Health".to_string(), "Science".to_string()];
        profile.reputation_score = 100.0;

        let result = update_aletheian_profile(profile.clone());
        assert!(result.is_ok());

        let updated_profile = result.unwrap();
        assert_eq!(updated_profile.specializations.len(), 2);
        assert_eq!(updated_profile.reputation_score, 100.0);

        // Verify the update persisted
        let retrieved = get_aletheian_profile(user_id).unwrap();
        assert_eq!(retrieved.specializations.len(), 2);
        assert_eq!(retrieved.reputation_score, 100.0);
    }

    #[test]
    fn test_update_nonexistent_aletheian_profile() {
        let profile = AletheianProfile {
            user_id: "nonexistent_user".to_string(),
            specializations: vec!["Test".to_string()],
            reputation_score: 0.0,
            total_claims_processed: 0,
            accuracy_rate: 0.0,
            rank: AletheianRank::Novice,
            badges: Vec::new(),
            warnings: 0,
            is_approved: false,
            stripe_account_id: None,
        };

        let result = update_aletheian_profile(profile);
        assert!(result.is_err());

        let error = result.unwrap_err();
        assert_eq!(error.code, 404);
        assert_eq!(error.message, "Aletheian profile not found");
    }

    #[test]
    fn test_approve_aletheian() {
        let user_id = "user_approve_test".to_string();
        let specializations = vec!["Economics".to_string()];

        // Create profile
        create_aletheian_profile(user_id.clone(), specializations).unwrap();

        // Approve the Aletheian
        let result = approve_aletheian(user_id.clone(), true);
        assert!(result.is_ok());

        let approved_profile = result.unwrap();
        assert!(approved_profile.is_approved);

        // Verify approval persisted
        let retrieved = get_aletheian_profile(user_id).unwrap();
        assert!(retrieved.is_approved);
    }

    #[test]
    fn test_disapprove_aletheian() {
        let user_id = "user_disapprove_test".to_string();
        let specializations = vec!["Environment".to_string()];

        // Create and approve profile
        create_aletheian_profile(user_id.clone(), specializations).unwrap();
        approve_aletheian(user_id.clone(), true).unwrap();

        // Disapprove the Aletheian
        let result = approve_aletheian(user_id.clone(), false);
        assert!(result.is_ok());

        let disapproved_profile = result.unwrap();
        assert!(!disapproved_profile.is_approved);
    }

    #[test]
    fn test_update_reputation() {
        let user_id = "user_reputation_test".to_string();
        let specializations = vec!["Social".to_string()];

        // Create profile
        create_aletheian_profile(user_id.clone(), specializations).unwrap();

        // Update reputation with positive score
        let result = update_reputation(user_id.clone(), 50.0);
        assert!(result.is_ok());

        let updated_profile = result.unwrap();
        assert_eq!(updated_profile.reputation_score, 50.0);
        assert_eq!(updated_profile.total_claims_processed, 1);
        assert_eq!(updated_profile.rank, AletheianRank::Apprentice); // 50 points = Apprentice

        // Update reputation again
        let result2 = update_reputation(user_id.clone(), 25.0);
        assert!(result2.is_ok());

        let updated_profile2 = result2.unwrap();
        assert_eq!(updated_profile2.reputation_score, 75.0);
        assert_eq!(updated_profile2.total_claims_processed, 2);
    }

    #[test]
    fn test_reputation_rank_calculation() {
        let test_cases = vec![
            (0.0, AletheianRank::Novice),
            (25.0, AletheianRank::Novice),
            (50.0, AletheianRank::Apprentice),
            (150.0, AletheianRank::Apprentice),
            (200.0, AletheianRank::Journeyman),
            (350.0, AletheianRank::Journeyman),
            (500.0, AletheianRank::Expert),
            (750.0, AletheianRank::Expert),
            (1000.0, AletheianRank::Master),
            (1500.0, AletheianRank::Master),
        ];

        for (score, expected_rank) in test_cases {
            let calculated_rank = calculate_rank(score);
            assert_eq!(calculated_rank, expected_rank, "Score {} should be rank {:?}", score, expected_rank);
        }
    }

    #[test]
    fn test_add_warning() {
        let user_id = "user_warning_test".to_string();
        let specializations = vec!["Other".to_string()];

        // Create profile
        create_aletheian_profile(user_id.clone(), specializations).unwrap();

        // Add warning
        let result = add_warning(user_id.clone());
        assert!(result.is_ok());

        let profile_with_warning = result.unwrap();
        assert_eq!(profile_with_warning.warnings, 1);

        // Add another warning
        let result2 = add_warning(user_id.clone());
        assert!(result2.is_ok());

        let profile_with_warnings = result2.unwrap();
        assert_eq!(profile_with_warnings.warnings, 2);
    }

    #[test]
    fn test_add_badge() {
        let user_id = "user_badge_test".to_string();
        let specializations = vec!["Science".to_string()];

        // Create profile
        create_aletheian_profile(user_id.clone(), specializations).unwrap();

        // Add badge
        let badge_name = "First Verification".to_string();
        let result = add_badge(user_id.clone(), badge_name.clone());
        assert!(result.is_ok());

        let profile_with_badge = result.unwrap();
        assert_eq!(profile_with_badge.badges.len(), 1);
        assert!(profile_with_badge.badges.contains(&badge_name));

        // Add another badge
        let second_badge = "Accuracy Expert".to_string();
        let result2 = add_badge(user_id.clone(), second_badge.clone());
        assert!(result2.is_ok());

        let profile_with_badges = result2.unwrap();
        assert_eq!(profile_with_badges.badges.len(), 2);
        assert!(profile_with_badges.badges.contains(&badge_name));
        assert!(profile_with_badges.badges.contains(&second_badge));
    }

    #[test]
    fn test_add_duplicate_badge() {
        let user_id = "user_duplicate_badge_test".to_string();
        let specializations = vec!["Health".to_string()];

        // Create profile
        create_aletheian_profile(user_id.clone(), specializations).unwrap();

        // Add badge
        let badge_name = "Expert Verifier".to_string();
        add_badge(user_id.clone(), badge_name.clone()).unwrap();

        // Try to add the same badge again
        let result = add_badge(user_id.clone(), badge_name.clone());
        assert!(result.is_ok());

        let profile = result.unwrap();
        assert_eq!(profile.badges.len(), 1); // Should still be 1, not 2
        assert!(profile.badges.contains(&badge_name));
    }

    #[test]
    fn test_get_approved_aletheians() {
        let user_ids = vec!["approved_1", "approved_2", "not_approved"];
        
        // Create profiles
        for user_id in &user_ids {
            create_aletheian_profile(
                user_id.to_string(),
                vec!["Test".to_string()],
            ).unwrap();
        }

        // Approve first two
        approve_aletheian("approved_1".to_string(), true).unwrap();
        approve_aletheian("approved_2".to_string(), true).unwrap();

        let approved_aletheians = get_approved_aletheians();
        assert_eq!(approved_aletheians.len(), 2);

        let approved_ids: Vec<String> = approved_aletheians.iter()
            .map(|p| p.user_id.clone())
            .collect();
        assert!(approved_ids.contains(&"approved_1".to_string()));
        assert!(approved_ids.contains(&"approved_2".to_string()));
        assert!(!approved_ids.contains(&"not_approved".to_string()));
    }

    #[test]
    fn test_get_pending_aletheians() {
        let user_ids = vec!["pending_1", "pending_2", "approved_one"];
        
        // Create profiles
        for user_id in &user_ids {
            create_aletheian_profile(
                user_id.to_string(),
                vec!["Test".to_string()],
            ).unwrap();
        }

        // Approve only one
        approve_aletheian("approved_one".to_string(), true).unwrap();

        let pending_aletheians = get_pending_aletheians();
        assert_eq!(pending_aletheians.len(), 2);

        let pending_ids: Vec<String> = pending_aletheians.iter()
            .map(|p| p.user_id.clone())
            .collect();
        assert!(pending_ids.contains(&"pending_1".to_string()));
        assert!(pending_ids.contains(&"pending_2".to_string()));
        assert!(!pending_ids.contains(&"approved_one".to_string()));
    }

    #[test]
    fn test_specializations() {
        let user_id = "user_specializations_test".to_string();
        let specializations = vec![
            "Health".to_string(),
            "Science".to_string(),
            "Technology".to_string(),
            "Politics".to_string(),
        ];

        let profile = create_aletheian_profile(user_id.clone(), specializations.clone()).unwrap();
        assert_eq!(profile.specializations.len(), 4);
        
        for specialization in &specializations {
            assert!(profile.specializations.contains(specialization));
        }
    }

    #[test]
    fn test_negative_reputation_update() {
        let user_id = "user_negative_rep_test".to_string();
        let specializations = vec!["Test".to_string()];

        // Create profile with some initial reputation
        create_aletheian_profile(user_id.clone(), specializations).unwrap();
        update_reputation(user_id.clone(), 100.0).unwrap();

        // Apply negative reputation change
        let result = update_reputation(user_id.clone(), -30.0);
        assert!(result.is_ok());

        let updated_profile = result.unwrap();
        assert_eq!(updated_profile.reputation_score, 70.0);
        assert_eq!(updated_profile.total_claims_processed, 2);
    }
}
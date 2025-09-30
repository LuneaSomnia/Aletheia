#[cfg(test)]
mod tests {
    use super::*;
    use shared::{EscalationReason, EscalationStatus};

    #[test]
    fn test_create_escalation() {
        let escalation = create_escalation(
            "claim_123".to_string(),
            "user_456".to_string(),
            EscalationReason::DisagreeWithVerdict,
            "I disagree with the verdict because...".to_string(),
        );

        assert!(escalation.is_ok());
        let escalation = escalation.unwrap();
        assert_eq!(escalation.claim_id, "claim_123");
        assert_eq!(escalation.escalated_by, "user_456");
        assert_eq!(escalation.reason, EscalationReason::DisagreeWithVerdict);
        assert_eq!(escalation.status, EscalationStatus::Open);
        assert!(escalation.resolved_at.is_none());
        assert!(escalation.resolution.is_none());
    }

    #[test]
    fn test_get_escalation() {
        let escalation = create_escalation(
            "claim_123".to_string(),
            "user_456".to_string(),
            EscalationReason::BiasedAnalysis,
            "The analysis seems biased".to_string(),
        ).unwrap();

        let retrieved = get_escalation(escalation.id.clone());
        assert!(retrieved.is_ok());
        let retrieved = retrieved.unwrap();
        assert_eq!(retrieved.id, escalation.id);
        assert_eq!(retrieved.claim_id, "claim_123");
        assert_eq!(retrieved.reason, EscalationReason::BiasedAnalysis);
    }

    #[test]
    fn test_get_nonexistent_escalation() {
        let result = get_escalation("nonexistent_id".to_string());
        assert!(result.is_err());
        let error = result.unwrap_err();
        assert_eq!(error.code, 404);
        assert_eq!(error.message, "Escalation not found");
    }

    #[test]
    fn test_update_escalation_status() {
        let escalation = create_escalation(
            "claim_123".to_string(),
            "user_456".to_string(),
            EscalationReason::InsufficientEvidence,
            "Not enough evidence provided".to_string(),
        ).unwrap();

        let updated = update_escalation_status(
            escalation.id.clone(),
            EscalationStatus::UnderReview,
            None,
        );

        assert!(updated.is_ok());
        let updated = updated.unwrap();
        assert_eq!(updated.status, EscalationStatus::UnderReview);
        assert!(updated.resolved_at.is_none());

        // Test resolving the escalation
        let resolved = update_escalation_status(
            escalation.id.clone(),
            EscalationStatus::Resolved,
            Some("Issue has been addressed".to_string()),
        );

        assert!(resolved.is_ok());
        let resolved = resolved.unwrap();
        assert_eq!(resolved.status, EscalationStatus::Resolved);
        assert!(resolved.resolved_at.is_some());
        assert_eq!(resolved.resolution, Some("Issue has been addressed".to_string()));
    }

    #[test]
    fn test_get_claim_escalations() {
        let claim_id = "claim_789".to_string();
        
        // Create multiple escalations for the same claim
        create_escalation(
            claim_id.clone(),
            "user_1".to_string(),
            EscalationReason::DisagreeWithVerdict,
            "First escalation".to_string(),
        ).unwrap();

        create_escalation(
            claim_id.clone(),
            "user_2".to_string(),
            EscalationReason::BiasedAnalysis,
            "Second escalation".to_string(),
        ).unwrap();

        // Create escalation for different claim
        create_escalation(
            "different_claim".to_string(),
            "user_3".to_string(),
            EscalationReason::TechnicalIssue,
            "Different claim escalation".to_string(),
        ).unwrap();

        let claim_escalations = get_claim_escalations(claim_id);
        assert_eq!(claim_escalations.len(), 2);
        
        for escalation in &claim_escalations {
            assert_eq!(escalation.claim_id, "claim_789");
        }
    }

    #[test]
    fn test_get_user_escalations() {
        let user_id = "user_escalator".to_string();
        
        // Create multiple escalations by the same user
        create_escalation(
            "claim_1".to_string(),
            user_id.clone(),
            EscalationReason::DisagreeWithVerdict,
            "First user escalation".to_string(),
        ).unwrap();

        create_escalation(
            "claim_2".to_string(),
            user_id.clone(),
            EscalationReason::InappropriateContent,
            "Second user escalation".to_string(),
        ).unwrap();

        // Create escalation by different user
        create_escalation(
            "claim_3".to_string(),
            "different_user".to_string(),
            EscalationReason::Other,
            "Different user escalation".to_string(),
        ).unwrap();

        let user_escalations = get_user_escalations(user_id);
        assert_eq!(user_escalations.len(), 2);
        
        for escalation in &user_escalations {
            assert_eq!(escalation.escalated_by, "user_escalator");
        }
    }

    #[test]
    fn test_get_open_escalations() {
        // Create escalations with different statuses
        let open_escalation = create_escalation(
            "claim_open".to_string(),
            "user_1".to_string(),
            EscalationReason::DisagreeWithVerdict,
            "Open escalation".to_string(),
        ).unwrap();

        let under_review_escalation = create_escalation(
            "claim_review".to_string(),
            "user_2".to_string(),
            EscalationReason::BiasedAnalysis,
            "Under review escalation".to_string(),
        ).unwrap();

        // Update one to under review
        update_escalation_status(
            under_review_escalation.id,
            EscalationStatus::UnderReview,
            None,
        ).unwrap();

        let open_escalations = get_open_escalations();
        assert_eq!(open_escalations.len(), 1);
        assert_eq!(open_escalations[0].id, open_escalation.id);
        assert_eq!(open_escalations[0].status, EscalationStatus::Open);
    }

    #[test]
    fn test_get_escalations_under_review() {
        // Create escalation and put it under review
        let escalation = create_escalation(
            "claim_review_test".to_string(),
            "user_reviewer".to_string(),
            EscalationReason::TechnicalIssue,
            "Technical issue escalation".to_string(),
        ).unwrap();

        update_escalation_status(
            escalation.id.clone(),
            EscalationStatus::UnderReview,
            None,
        ).unwrap();

        let under_review = get_escalations_under_review();
        assert_eq!(under_review.len(), 1);
        assert_eq!(under_review[0].id, escalation.id);
        assert_eq!(under_review[0].status, EscalationStatus::UnderReview);
    }

    #[test]
    fn test_escalation_id_generation() {
        let escalation1 = create_escalation(
            "claim_1".to_string(),
            "user_1".to_string(),
            EscalationReason::DisagreeWithVerdict,
            "First escalation".to_string(),
        ).unwrap();

        let escalation2 = create_escalation(
            "claim_2".to_string(),
            "user_2".to_string(),
            EscalationReason::BiasedAnalysis,
            "Second escalation".to_string(),
        ).unwrap();

        // IDs should be unique
        assert_ne!(escalation1.id, escalation2.id);
        
        // IDs should follow the expected format
        assert!(escalation1.id.starts_with("escalation_claim_1_"));
        assert!(escalation2.id.starts_with("escalation_claim_2_"));
    }

    #[test]
    fn test_escalation_reasons() {
        let reasons = vec![
            EscalationReason::DisagreeWithVerdict,
            EscalationReason::InappropriateContent,
            EscalationReason::BiasedAnalysis,
            EscalationReason::InsufficientEvidence,
            EscalationReason::TechnicalIssue,
            EscalationReason::Other,
        ];

        for (i, reason) in reasons.iter().enumerate() {
            let escalation = create_escalation(
                format!("claim_{}", i),
                format!("user_{}", i),
                reason.clone(),
                format!("Escalation with reason {:?}", reason),
            ).unwrap();

            assert_eq!(escalation.reason, *reason);
        }
    }
}
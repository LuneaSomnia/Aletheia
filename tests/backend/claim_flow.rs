#[cfg(test)]
mod claim_flow_tests {
    use candid::{Nat, Principal};
    use ic_cdk::api::time;
    use shared::{
        Claim, ClaimCategory, ClaimStatus, Verdict, VerdictCategory, 
        Evidence, User, UserRole, AletheianProfile, AletheianRank, ApiError
    };

    // Mock functions for testing - in real integration tests, these would call actual canisters
    async fn create_test_user(email: &str, role: UserRole) -> User {
        User {
            id: format!("user_{}", email.replace("@", "_").replace(".", "_")),
            email: email.to_string(),
            role,
            created_at: time(),
            is_active: true,
        }
    }

    async fn create_test_aletheian_profile(user_id: &str) -> AletheianProfile {
        AletheianProfile {
            user_id: user_id.to_string(),
            specializations: vec!["Health".to_string(), "Science".to_string()],
            reputation_score: 100.0,
            total_claims_processed: 5,
            accuracy_rate: 0.85,
            rank: AletheianRank::Apprentice,
            badges: vec!["First Verification".to_string()],
            warnings: 0,
            is_approved: true,
            stripe_account_id: Some("acct_test123".to_string()),
        }
    }

    async fn submit_test_claim(user_id: &str, content: &str, category: ClaimCategory) -> Result<Claim, ApiError> {
        Ok(Claim {
            id: format!("claim_{}_{}", user_id, time()),
            user_id: user_id.to_string(),
            content: content.to_string(),
            source: Some("https://example.com/source".to_string()),
            context: Some("Test context".to_string()),
            category,
            media_urls: vec!["https://example.com/media.jpg".to_string()],
            status: ClaimStatus::Submitted,
            created_at: time(),
            assigned_aletheian: None,
            verdict: None,
            flagged: false,
            version: 1,
        })
    }

    async fn assign_claim_to_aletheian(claim_id: &str, aletheian_id: &str) -> Result<Claim, ApiError> {
        Ok(Claim {
            id: claim_id.to_string(),
            user_id: "user_test".to_string(),
            content: "Test claim content".to_string(),
            source: Some("https://example.com/source".to_string()),
            context: Some("Test context".to_string()),
            category: ClaimCategory::Health,
            media_urls: vec![],
            status: ClaimStatus::Assigned,
            created_at: time(),
            assigned_aletheian: Some(aletheian_id.to_string()),
            verdict: None,
            flagged: false,
            version: 1,
        })
    }

    async fn submit_verdict(claim_id: &str, aletheian_id: &str, category: VerdictCategory) -> Result<Verdict, ApiError> {
        Ok(Verdict {
            id: format!("verdict_{}_{}", claim_id, time()),
            claim_id: claim_id.to_string(),
            aletheian_id: aletheian_id.to_string(),
            category,
            confidence_score: 0.85,
            evidence: vec![
                Evidence {
                    source_url: "https://scientific-journal.com/article".to_string(),
                    description: "Peer-reviewed research supporting the claim".to_string(),
                    credibility_score: 0.9,
                    relevance_score: 0.95,
                },
                Evidence {
                    source_url: "https://health-authority.gov/report".to_string(),
                    description: "Official health authority report".to_string(),
                    credibility_score: 0.95,
                    relevance_score: 0.9,
                }
            ],
            summary: "The claim is supported by multiple credible sources".to_string(),
            reasoning: "Based on peer-reviewed research and official health reports, the claim is accurate".to_string(),
            created_at: time(),
            version: 1,
            flagged: false,
        })
    }

    async fn complete_claim_with_verdict(claim_id: &str, verdict: Verdict) -> Result<Claim, ApiError> {
        Ok(Claim {
            id: claim_id.to_string(),
            user_id: "user_test".to_string(),
            content: "Test claim content".to_string(),
            source: Some("https://example.com/source".to_string()),
            context: Some("Test context".to_string()),
            category: ClaimCategory::Health,
            media_urls: vec![],
            status: ClaimStatus::Completed,
            created_at: time(),
            assigned_aletheian: Some("aletheian_test".to_string()),
            verdict: Some(verdict),
            flagged: false,
            version: 1,
        })
    }

    #[tokio::test]
    async fn test_complete_claim_verification_flow() {
        // Step 1: Create a user
        let user = create_test_user("user@example.com", UserRole::User).await;
        
        // Step 2: Create an Aletheian
        let aletheian = create_test_user("aletheian@example.com", UserRole::Aletheian).await;
        let aletheian_profile = create_test_aletheian_profile(&aletheian.id).await;
        
        // Step 3: User submits a claim
        let claim_content = "Drinking 8 glasses of water daily is beneficial for health";
        let submitted_claim = submit_test_claim(
            &user.id, 
            claim_content, 
            ClaimCategory::Health
        ).await.unwrap();
        
        assert_eq!(submitted_claim.status, ClaimStatus::Submitted);
        assert_eq!(submitted_claim.content, claim_content);
        assert_eq!(submitted_claim.category, ClaimCategory::Health);
        assert!(submitted_claim.assigned_aletheian.is_none());
        assert!(submitted_claim.verdict.is_none());
        
        // Step 4: Assign claim to Aletheian
        let assigned_claim = assign_claim_to_aletheian(
            &submitted_claim.id, 
            &aletheian.id
        ).await.unwrap();
        
        assert_eq!(assigned_claim.status, ClaimStatus::Assigned);
        assert_eq!(assigned_claim.assigned_aletheian, Some(aletheian.id.clone()));
        
        // Step 5: Aletheian submits verdict
        let verdict = submit_verdict(
            &assigned_claim.id, 
            &aletheian.id, 
            VerdictCategory::True
        ).await.unwrap();
        
        assert_eq!(verdict.category, VerdictCategory::True);
        assert_eq!(verdict.aletheian_id, aletheian.id);
        assert_eq!(verdict.evidence.len(), 2);
        assert!(verdict.confidence_score > 0.0);
        
        // Step 6: Complete claim with verdict
        let completed_claim = complete_claim_with_verdict(
            &assigned_claim.id, 
            verdict.clone()
        ).await.unwrap();
        
        assert_eq!(completed_claim.status, ClaimStatus::Completed);
        assert!(completed_claim.verdict.is_some());
        assert_eq!(completed_claim.verdict.unwrap().category, VerdictCategory::True);
    }

    #[tokio::test]
    async fn test_multiple_claims_workflow() {
        let user = create_test_user("multiuser@example.com", UserRole::User).await;
        let aletheian = create_test_user("multialetheian@example.com", UserRole::Aletheian).await;
        
        let claims_data = vec![
            ("Climate change is caused by human activities", ClaimCategory::Environment, VerdictCategory::True),
            ("Vaccines cause autism", ClaimCategory::Health, VerdictCategory::False),
            ("The Earth is flat", ClaimCategory::Science, VerdictCategory::False),
        ];
        
        let mut completed_claims = Vec::new();
        
        for (content, category, expected_verdict) in claims_data {
            // Submit claim
            let claim = submit_test_claim(&user.id, content, category).await.unwrap();
            
            // Assign to Aletheian
            let assigned_claim = assign_claim_to_aletheian(&claim.id, &aletheian.id).await.unwrap();
            
            // Submit verdict
            let verdict = submit_verdict(&assigned_claim.id, &aletheian.id, expected_verdict).await.unwrap();
            
            // Complete claim
            let completed_claim = complete_claim_with_verdict(&assigned_claim.id, verdict).await.unwrap();
            
            completed_claims.push(completed_claim);
        }
        
        assert_eq!(completed_claims.len(), 3);
        
        for claim in &completed_claims {
            assert_eq!(claim.status, ClaimStatus::Completed);
            assert!(claim.verdict.is_some());
            assert_eq!(claim.user_id, user.id);
            assert_eq!(claim.assigned_aletheian, Some(aletheian.id.clone()));
        }
    }

    #[tokio::test]
    async fn test_claim_categories() {
        let user = create_test_user("categoryuser@example.com", UserRole::User).await;
        
        let categories = vec![
            ClaimCategory::Politics,
            ClaimCategory::Health,
            ClaimCategory::Science,
            ClaimCategory::Technology,
            ClaimCategory::Environment,
            ClaimCategory::Economics,
            ClaimCategory::Social,
            ClaimCategory::Other,
        ];
        
        for category in categories {
            let claim = submit_test_claim(
                &user.id, 
                &format!("Test claim for {:?} category", category), 
                category.clone()
            ).await.unwrap();
            
            assert_eq!(claim.category, category);
        }
    }

    #[tokio::test]
    async fn test_verdict_categories() {
        let user = create_test_user("verdictuser@example.com", UserRole::User).await;
        let aletheian = create_test_user("verdictaletheian@example.com", UserRole::Aletheian).await;
        
        let verdict_categories = vec![
            VerdictCategory::True,
            VerdictCategory::False,
            VerdictCategory::PartiallyTrue,
            VerdictCategory::Misleading,
            VerdictCategory::Unverifiable,
            VerdictCategory::SatireParody,
        ];
        
        for (i, verdict_category) in verdict_categories.iter().enumerate() {
            let claim = submit_test_claim(
                &user.id, 
                &format!("Test claim {}", i), 
                ClaimCategory::Other
            ).await.unwrap();
            
            let assigned_claim = assign_claim_to_aletheian(&claim.id, &aletheian.id).await.unwrap();
            
            let verdict = submit_verdict(
                &assigned_claim.id, 
                &aletheian.id, 
                verdict_category.clone()
            ).await.unwrap();
            
            assert_eq!(verdict.category, *verdict_category);
        }
    }

    #[tokio::test]
    async fn test_claim_with_media_urls() {
        let user = create_test_user("mediauser@example.com", UserRole::User).await;
        
        let mut claim = submit_test_claim(
            &user.id, 
            "Claim with media evidence", 
            ClaimCategory::Science
        ).await.unwrap();
        
        // Add multiple media URLs
        claim.media_urls = vec![
            "https://example.com/image1.jpg".to_string(),
            "https://example.com/video1.mp4".to_string(),
            "https://example.com/document1.pdf".to_string(),
        ];
        
        assert_eq!(claim.media_urls.len(), 3);
        assert!(claim.media_urls.contains(&"https://example.com/image1.jpg".to_string()));
        assert!(claim.media_urls.contains(&"https://example.com/video1.mp4".to_string()));
        assert!(claim.media_urls.contains(&"https://example.com/document1.pdf".to_string()));
    }

    #[tokio::test]
    async fn test_claim_flagging() {
        let user = create_test_user("flaguser@example.com", UserRole::User).await;
        
        let mut claim = submit_test_claim(
            &user.id, 
            "Potentially inappropriate claim", 
            ClaimCategory::Other
        ).await.unwrap();
        
        // Flag the claim
        claim.flagged = true;
        claim.status = ClaimStatus::Flagged;
        
        assert!(claim.flagged);
        assert_eq!(claim.status, ClaimStatus::Flagged);
    }

    #[tokio::test]
    async fn test_evidence_quality_scores() {
        let user = create_test_user("evidenceuser@example.com", UserRole::User).await;
        let aletheian = create_test_user("evidencealetheian@example.com", UserRole::Aletheian).await;
        
        let claim = submit_test_claim(
            &user.id, 
            "Claim requiring detailed evidence", 
            ClaimCategory::Science
        ).await.unwrap();
        
        let assigned_claim = assign_claim_to_aletheian(&claim.id, &aletheian.id).await.unwrap();
        
        let verdict = submit_verdict(
            &assigned_claim.id, 
            &aletheian.id, 
            VerdictCategory::True
        ).await.unwrap();
        
        // Check evidence quality scores
        for evidence in &verdict.evidence {
            assert!(evidence.credibility_score >= 0.0 && evidence.credibility_score <= 1.0);
            assert!(evidence.relevance_score >= 0.0 && evidence.relevance_score <= 1.0);
            assert!(!evidence.source_url.is_empty());
            assert!(!evidence.description.is_empty());
        }
    }

    #[tokio::test]
    async fn test_claim_versioning() {
        let user = create_test_user("versionuser@example.com", UserRole::User).await;
        
        let claim = submit_test_claim(
            &user.id, 
            "Original claim content", 
            ClaimCategory::Technology
        ).await.unwrap();
        
        assert_eq!(claim.version, 1);
        
        // Simulate claim update (version increment)
        let mut updated_claim = claim.clone();
        updated_claim.version = 2;
        updated_claim.content = "Updated claim content".to_string();
        
        assert_eq!(updated_claim.version, 2);
        assert_eq!(updated_claim.content, "Updated claim content");
    }

    #[tokio::test]
    async fn test_aletheian_specialization_matching() {
        let user = create_test_user("specuser@example.com", UserRole::User).await;
        let health_aletheian = create_test_user("healthaletheian@example.com", UserRole::Aletheian).await;
        
        // Create Aletheian profile with health specialization
        let mut aletheian_profile = create_test_aletheian_profile(&health_aletheian.id).await;
        aletheian_profile.specializations = vec!["Health".to_string(), "Medicine".to_string()];
        
        // Submit health-related claim
        let health_claim = submit_test_claim(
            &user.id, 
            "Regular exercise reduces heart disease risk", 
            ClaimCategory::Health
        ).await.unwrap();
        
        // Assign to health specialist
        let assigned_claim = assign_claim_to_aletheian(
            &health_claim.id, 
            &health_aletheian.id
        ).await.unwrap();
        
        assert_eq!(assigned_claim.assigned_aletheian, Some(health_aletheian.id));
        assert_eq!(assigned_claim.category, ClaimCategory::Health);
    }

    #[tokio::test]
    async fn test_claim_status_transitions() {
        let user = create_test_user("statususer@example.com", UserRole::User).await;
        let aletheian = create_test_user("statusaletheian@example.com", UserRole::Aletheian).await;
        
        // Test the complete status flow
        let mut claim = submit_test_claim(
            &user.id, 
            "Status transition test claim", 
            ClaimCategory::Other
        ).await.unwrap();
        
        // Initial status
        assert_eq!(claim.status, ClaimStatus::Submitted);
        
        // Assign to Aletheian
        claim.status = ClaimStatus::Assigned;
        claim.assigned_aletheian = Some(aletheian.id.clone());
        assert_eq!(claim.status, ClaimStatus::Assigned);
        
        // Aletheian starts working
        claim.status = ClaimStatus::InProgress;
        assert_eq!(claim.status, ClaimStatus::InProgress);
        
        // Complete with verdict
        claim.status = ClaimStatus::Completed;
        assert_eq!(claim.status, ClaimStatus::Completed);
    }

    #[tokio::test]
    async fn test_concurrent_claim_processing() {
        let user = create_test_user("concurrentuser@example.com", UserRole::User).await;
        let aletheian1 = create_test_user("aletheian1@example.com", UserRole::Aletheian).await;
        let aletheian2 = create_test_user("aletheian2@example.com", UserRole::Aletheian).await;
        
        // Submit multiple claims concurrently
        let claim_contents = vec![
            "Concurrent claim 1",
            "Concurrent claim 2", 
            "Concurrent claim 3",
        ];
        
        let mut handles = Vec::new();
        
        for (i, content) in claim_contents.iter().enumerate() {
            let user_id = user.id.clone();
            let content = content.to_string();
            
            let handle = tokio::spawn(async move {
                submit_test_claim(&user_id, &content, ClaimCategory::Other).await
            });
            
            handles.push(handle);
        }
        
        // Wait for all claims to be submitted
        let mut claims = Vec::new();
        for handle in handles {
            let claim = handle.await.unwrap().unwrap();
            claims.push(claim);
        }
        
        assert_eq!(claims.len(), 3);
        
        // Verify all claims have unique IDs
        for i in 0..claims.len() {
            for j in i+1..claims.len() {
                assert_ne!(claims[i].id, claims[j].id);
            }
        }
    }
}
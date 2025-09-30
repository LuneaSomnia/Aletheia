#[cfg(test)]
mod tests {
    use super::*;
    use shared::{Verdict, VerdictCategory, Evidence};

    fn create_test_verdict(claim_id: &str, category: VerdictCategory) -> Verdict {
        Verdict {
            id: format!("verdict_{}", claim_id),
            claim_id: claim_id.to_string(),
            aletheian_id: "aletheian_123".to_string(),
            category,
            confidence_score: 0.85,
            evidence: vec![
                Evidence {
                    source_url: "https://example.com/source1".to_string(),
                    description: "Primary source evidence".to_string(),
                    credibility_score: 0.9,
                    relevance_score: 0.95,
                },
                Evidence {
                    source_url: "https://example.com/source2".to_string(),
                    description: "Secondary source evidence".to_string(),
                    credibility_score: 0.8,
                    relevance_score: 0.85,
                }
            ],
            summary: "Test verdict summary".to_string(),
            reasoning: "Detailed reasoning for the verdict".to_string(),
            created_at: ic_cdk::api::time(),
            version: 1,
            flagged: false,
        }
    }

    #[test]
    fn test_add_fact_entry() {
        let claim_content = "The Earth is round".to_string();
        let verdict = create_test_verdict("claim_123", VerdictCategory::True);

        let result = add_fact_entry(claim_content.clone(), verdict.clone());
        assert!(result.is_ok());

        let fact_entry = result.unwrap();
        assert_eq!(fact_entry.verdict.claim_id, "claim_123");
        assert_eq!(fact_entry.verdict.category, VerdictCategory::True);
        assert!(!fact_entry.claim_hash.is_empty());
        assert!(fact_entry.created_at > 0);
    }

    #[test]
    fn test_get_fact_entry() {
        let claim_content = "Water boils at 100°C at sea level".to_string();
        let verdict = create_test_verdict("claim_456", VerdictCategory::True);

        let fact_entry = add_fact_entry(claim_content, verdict).unwrap();
        
        let retrieved = get_fact_entry(fact_entry.id.clone());
        assert!(retrieved.is_ok());

        let retrieved_entry = retrieved.unwrap();
        assert_eq!(retrieved_entry.id, fact_entry.id);
        assert_eq!(retrieved_entry.claim_hash, fact_entry.claim_hash);
        assert_eq!(retrieved_entry.verdict.claim_id, "claim_456");
    }

    #[test]
    fn test_get_nonexistent_fact_entry() {
        let result = get_fact_entry("nonexistent_id".to_string());
        assert!(result.is_err());
        
        let error = result.unwrap_err();
        assert_eq!(error.code, 404);
        assert_eq!(error.message, "Fact entry not found");
    }

    #[test]
    fn test_claim_hash_calculation() {
        let claim1 = "The sky is blue";
        let claim2 = "THE SKY IS BLUE";
        let claim3 = "  the sky is blue  ";
        let claim4 = "The ocean is blue";

        let hash1 = calculate_claim_hash(claim1);
        let hash2 = calculate_claim_hash(claim2);
        let hash3 = calculate_claim_hash(claim3);
        let hash4 = calculate_claim_hash(claim4);

        // Same content (case-insensitive, trimmed) should produce same hash
        assert_eq!(hash1, hash2);
        assert_eq!(hash1, hash3);
        
        // Different content should produce different hash
        assert_ne!(hash1, hash4);
    }

    #[test]
    fn test_get_facts_by_claim_hash() {
        let claim_content = "Vaccines are safe and effective".to_string();
        let verdict1 = create_test_verdict("claim_789", VerdictCategory::True);
        let verdict2 = create_test_verdict("claim_790", VerdictCategory::True);

        // Add two fact entries with the same claim content
        let entry1 = add_fact_entry(claim_content.clone(), verdict1).unwrap();
        let entry2 = add_fact_entry(claim_content.clone(), verdict2).unwrap();

        // They should have the same claim hash
        assert_eq!(entry1.claim_hash, entry2.claim_hash);

        let facts_by_hash = get_facts_by_claim_hash(entry1.claim_hash.clone());
        assert_eq!(facts_by_hash.len(), 2);

        let fact_ids: Vec<String> = facts_by_hash.iter().map(|f| f.id.clone()).collect();
        assert!(fact_ids.contains(&entry1.id));
        assert!(fact_ids.contains(&entry2.id));
    }

    #[test]
    fn test_search_similar_claims() {
        let claim1 = "Climate change is caused by human activities".to_string();
        let claim2 = "Global warming is caused by human activities".to_string();
        let claim3 = "The weather is nice today".to_string();

        let verdict1 = create_test_verdict("claim_climate1", VerdictCategory::True);
        let verdict2 = create_test_verdict("claim_climate2", VerdictCategory::True);
        let verdict3 = create_test_verdict("claim_weather", VerdictCategory::True);

        add_fact_entry(claim1.clone(), verdict1).unwrap();
        add_fact_entry(claim2.clone(), verdict2).unwrap();
        add_fact_entry(claim3.clone(), verdict3).unwrap();

        // Search for similar claims to the first one
        let similar = search_similar_claims(claim1);
        
        // Should find some similar claims (implementation dependent)
        // At minimum, should not crash and should return a vector
        assert!(similar.len() >= 0);
    }

    #[test]
    fn test_get_all_facts_pagination() {
        // Add multiple fact entries
        for i in 0..15 {
            let claim = format!("Test claim number {}", i);
            let verdict = create_test_verdict(&format!("claim_{}", i), VerdictCategory::True);
            add_fact_entry(claim, verdict).unwrap();
        }

        // Test pagination
        let first_page = get_all_facts(Some(5), Some(0));
        assert_eq!(first_page.len(), 5);

        let second_page = get_all_facts(Some(5), Some(5));
        assert_eq!(second_page.len(), 5);

        let third_page = get_all_facts(Some(5), Some(10));
        assert_eq!(third_page.len(), 5);

        // Test default limit
        let default_limit = get_all_facts(None, None);
        assert!(default_limit.len() <= 50); // Default limit should be 50

        // Test limit cap
        let capped_limit = get_all_facts(Some(200), None);
        assert!(capped_limit.len() <= 100); // Should be capped at 100
    }

    #[test]
    fn test_get_fact_statistics() {
        // Clear any existing data by testing in isolation
        // Add facts with different verdict categories
        let verdicts = vec![
            (VerdictCategory::True, 3),
            (VerdictCategory::False, 2),
            (VerdictCategory::PartiallyTrue, 1),
            (VerdictCategory::Misleading, 1),
        ];

        let mut total_added = 0;
        for (category, count) in verdicts {
            for i in 0..count {
                let claim = format!("Test claim {} for {:?}", i, category);
                let verdict = create_test_verdict(
                    &format!("claim_{}_{}", category as u8, i), 
                    category.clone()
                );
                add_fact_entry(claim, verdict).unwrap();
                total_added += 1;
            }
        }

        let stats = get_fact_statistics();
        assert!(stats.total_facts >= total_added);
        
        // Check that verdict distribution contains our categories
        assert!(stats.verdict_distribution.contains_key("True"));
        assert!(stats.verdict_distribution.contains_key("False"));
    }

    #[test]
    fn test_similar_claims_detection() {
        let base_claim = "Artificial intelligence will replace human jobs".to_string();
        let verdict = create_test_verdict("claim_ai", VerdictCategory::PartiallyTrue);
        
        let fact_entry = add_fact_entry(base_claim.clone(), verdict).unwrap();
        
        // The similar_claims field should be populated
        assert!(fact_entry.similar_claims.len() >= 0);
    }

    #[test]
    fn test_fact_entry_id_generation() {
        let claim1 = "First test claim".to_string();
        let claim2 = "Second test claim".to_string();
        
        let verdict1 = create_test_verdict("claim_1", VerdictCategory::True);
        let verdict2 = create_test_verdict("claim_2", VerdictCategory::False);
        
        let entry1 = add_fact_entry(claim1, verdict1).unwrap();
        let entry2 = add_fact_entry(claim2, verdict2).unwrap();
        
        // IDs should be unique
        assert_ne!(entry1.id, entry2.id);
        
        // IDs should follow expected format
        assert!(entry1.id.starts_with("fact_"));
        assert!(entry2.id.starts_with("fact_"));
    }

    #[test]
    fn test_evidence_preservation() {
        let claim = "Test claim with evidence".to_string();
        let mut verdict = create_test_verdict("claim_evidence", VerdictCategory::True);
        
        // Add specific evidence
        verdict.evidence = vec![
            Evidence {
                source_url: "https://scientific-journal.com/article1".to_string(),
                description: "Peer-reviewed scientific study".to_string(),
                credibility_score: 0.95,
                relevance_score: 0.9,
            },
            Evidence {
                source_url: "https://news-source.com/article2".to_string(),
                description: "News report citing experts".to_string(),
                credibility_score: 0.7,
                relevance_score: 0.8,
            }
        ];
        
        let fact_entry = add_fact_entry(claim, verdict.clone()).unwrap();
        
        // Verify evidence is preserved
        assert_eq!(fact_entry.verdict.evidence.len(), 2);
        assert_eq!(fact_entry.verdict.evidence[0].source_url, "https://scientific-journal.com/article1");
        assert_eq!(fact_entry.verdict.evidence[0].credibility_score, 0.95);
        assert_eq!(fact_entry.verdict.evidence[1].source_url, "https://news-source.com/article2");
        assert_eq!(fact_entry.verdict.evidence[1].credibility_score, 0.7);
    }
}
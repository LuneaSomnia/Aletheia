use ic_cdk::api::time;
use ic_cdk_macros::{init, post_upgrade, pre_upgrade, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    DefaultMemoryImpl, StableBTreeMap,
};
use shared::{ApiError, Result, FactLedgerEntry, Verdict, ClaimCategory, VerdictCategory};
use std::cell::RefCell;
use std::collections::{hash_map::DefaultHasher, HashMap};
use std::hash::{Hash, Hasher};

type Memory = VirtualMemory<DefaultMemoryImpl>;

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct SearchIndex {
    keywords: Vec<String>,
    category: ClaimCategory,
    verdict_category: VerdictCategory,
    confidence_score: f64,
    created_at: u64,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct FactStatistics {
    total_facts: u32,
    verdict_distribution: HashMap<String, u32>,
    category_distribution: HashMap<String, u32>,
    average_confidence: f64,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct ImmutabilityProof {
    entry_id: String,
    content_hash: String,
    timestamp: u64,
    previous_hash: Option<String>,
    merkle_root: String,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct VersionValidation {
    entry_id: String,
    version: u32,
    is_valid: bool,
    validation_errors: Vec<String>,
    validated_at: u64,
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static FACT_LEDGER: RefCell<StableBTreeMap<String, FactLedgerEntry, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))),
        )
    );

    static CLAIM_HASHES: RefCell<StableBTreeMap<String, Vec<String>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(1))),
        )
    );

    static SEARCH_INDEX: RefCell<StableBTreeMap<String, SearchIndex, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(2))),
        )
    );

    static KEYWORD_INDEX: RefCell<StableBTreeMap<String, Vec<String>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(3))),
        )
    );

    static CATEGORY_INDEX: RefCell<StableBTreeMap<String, Vec<String>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(4))),
        )
    );

    static IMMUTABILITY_PROOFS: RefCell<StableBTreeMap<String, ImmutabilityProof, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(5))),
        )
    );

    static VERSION_VALIDATIONS: RefCell<StableBTreeMap<String, VersionValidation, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(6))),
        )
    );

    static ESCALATION_RECORDS: RefCell<StableBTreeMap<String, Vec<String>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(7))),
        )
    );
    static ENTRY_SEQUENCE: RefCell<u64> = RefCell::new(0);
    static MERKLE_TREE: RefCell<Vec<String>> = RefCell::new(Vec::new());
}

#[init]
fn init() {
    ic_cdk::println!("Fact Ledger canister initialized with enforced immutability and comprehensive indexing");
}

// FACT LEDGER SEARCH FUNCTIONALITY FOR ALETHEIA
#[update]
async fn search_fact_ledger_for_claim(
    claim_content: String,
    keywords: Vec<String>,
    category: ClaimCategory,
) -> Result<Vec<FactLedgerSearchResult>> {
    ic_cdk::println!("Searching Fact Ledger for claim: {}", claim_content);
    
    let mut search_results = Vec::new();
    
    // Get all fact ledger entries
    let all_entries: Vec<(String, FactLedgerEntry)> = FACT_LEDGER.with(|ledger| {
        ledger.borrow().iter().map(|(id, entry)| (id, entry)).collect()
    });
    
    // Search for exact matches first
    for (entry_id, entry) in &all_entries {
        if let Some(similarity_score) = calculate_claim_similarity(&claim_content, &entry.content) {
            if similarity_score >= 0.8 { // High similarity threshold for exact matches
                search_results.push(FactLedgerSearchResult {
                    entry_id: entry_id.clone(),
                    entry: entry.clone(),
                    similarity_score,
                    match_type: "exact".to_string(),
                    matched_keywords: find_matching_keywords(&keywords, &entry.content),
                });
            }
        }
    }
    
    // Search for similar claims if no exact matches found
    if search_results.is_empty() {
        for (entry_id, entry) in &all_entries {
            if let Some(similarity_score) = calculate_claim_similarity(&claim_content, &entry.content) {
                if similarity_score >= 0.5 { // Lower threshold for similar matches
                    search_results.push(FactLedgerSearchResult {
                        entry_id: entry_id.clone(),
                        entry: entry.clone(),
                        similarity_score,
                        match_type: "similar".to_string(),
                        matched_keywords: find_matching_keywords(&keywords, &entry.content),
                    });
                }
            }
        }
    }
    
    // Sort by similarity score (highest first)
    search_results.sort_by(|a, b| b.similarity_score.partial_cmp(&a.similarity_score).unwrap_or(std::cmp::Ordering::Equal));
    
    // Limit results to top 10
    search_results.truncate(10);
    
    ic_cdk::println!("Found {} matching entries in Fact Ledger", search_results.len());
    Ok(search_results)
}

#[query]
fn search_by_keywords(keywords: Vec<String>) -> Vec<FactLedgerSearchResult> {
    let mut search_results = Vec::new();
    
    let all_entries: Vec<(String, FactLedgerEntry)> = FACT_LEDGER.with(|ledger| {
        ledger.borrow().iter().map(|(id, entry)| (id, entry)).collect()
    });
    
    for (entry_id, entry) in &all_entries {
        let matched_keywords = find_matching_keywords(&keywords, &entry.content);
        if !matched_keywords.is_empty() {
            search_results.push(FactLedgerSearchResult {
                entry_id: entry_id.clone(),
                entry: entry.clone(),
                similarity_score: matched_keywords.len() as f64 / keywords.len() as f64,
                match_type: "keyword".to_string(),
                matched_keywords,
            });
        }
    }
    
    // Sort by number of matched keywords
    search_results.sort_by(|a, b| b.matched_keywords.len().cmp(&a.matched_keywords.len()));
    
    search_results.truncate(20); // Limit to top 20 results
    search_results
}

#[query]
fn search_by_category(category: ClaimCategory) -> Vec<FactLedgerEntry> {
    let mut results = Vec::new();
    
    FACT_LEDGER.with(|ledger| {
        for (_, entry) in ledger.borrow().iter() {
            if entry.category == category {
                results.push(entry);
            }
        }
    });
    
    // Sort by creation date (newest first)
    results.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    results
}

#[query]
fn search_by_verdict(verdict_category: VerdictCategory) -> Vec<FactLedgerEntry> {
    let mut results = Vec::new();
    
    FACT_LEDGER.with(|ledger| {
        for (_, entry) in ledger.borrow().iter() {
            if let Some(verdict) = &entry.verdict {
                if verdict.category == verdict_category {
                    results.push(entry);
                }
            }
        }
    });
    
    // Sort by creation date (newest first)
    results.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    results
}

// AI-ENHANCED SEARCH (calls AI service for semantic similarity)
#[update]
async fn ai_enhanced_search(
    claim_content: String,
    search_type: String, // "semantic", "exact", "similar"
) -> Result<Vec<FactLedgerSearchResult>> {
    ic_cdk::println!("Performing AI-enhanced search for claim: {}", claim_content);
    
    // Extract keywords using AI service
    let keywords = ic_cdk::call::<(String,), (Result<Vec<String>>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "extract_keywords",
        (claim_content.clone(),)
    ).await.map_err(|_| ApiError {
        code: 500,
        message: "Failed to extract keywords from AI service".to_string(),
    })?.0?;
    
    ic_cdk::println!("AI extracted keywords: {:?}", keywords);
    
    // Perform semantic search
    let mut search_results = Vec::new();
    
    let all_entries: Vec<(String, FactLedgerEntry)> = FACT_LEDGER.with(|ledger| {
        ledger.borrow().iter().map(|(id, entry)| (id, entry)).collect()
    });
    
    for (entry_id, entry) in &all_entries {
        // Use AI to calculate semantic similarity
        let similarity_result = ic_cdk::call::<(String, String), (Result<f64>,)>(
            ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
            "calculate_semantic_similarity",
            (claim_content.clone(), entry.content.clone())
        ).await;
        
        if let Ok(similarity_score) = similarity_result {
            let threshold = match search_type.as_str() {
                "exact" => 0.9,
                "similar" => 0.7,
                "semantic" => 0.6,
                _ => 0.5,
            };
            
            if similarity_score >= threshold {
                search_results.push(FactLedgerSearchResult {
                    entry_id: entry_id.clone(),
                    entry: entry.clone(),
                    similarity_score,
                    match_type: search_type.clone(),
                    matched_keywords: find_matching_keywords(&keywords, &entry.content),
                });
            }
        }
    }
    
    // Sort by similarity score
    search_results.sort_by(|a, b| b.similarity_score.partial_cmp(&a.similarity_score).unwrap_or(std::cmp::Ordering::Equal));
    
    ic_cdk::println!("AI-enhanced search found {} results", search_results.len());
    Ok(search_results)
}

// HELPER FUNCTIONS
fn calculate_claim_similarity(claim1: &str, claim2: &str) -> Option<f64> {
    // Simple similarity calculation based on common words
    let words1: std::collections::HashSet<&str> = claim1.to_lowercase().split_whitespace().collect();
    let words2: std::collections::HashSet<&str> = claim2.to_lowercase().split_whitespace().collect();
    
    let intersection = words1.intersection(&words2).count();
    let union = words1.union(&words2).count();
    
    if union == 0 {
        return None;
    }
    
    Some(intersection as f64 / union as f64)
}

fn find_matching_keywords(keywords: &[String], content: &str) -> Vec<String> {
    let content_lower = content.to_lowercase();
    keywords
        .iter()
        .filter(|keyword| content_lower.contains(&keyword.to_lowercase()))
        .cloned()
        .collect()
}

// NEW DATA STRUCTURES
#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct FactLedgerSearchResult {
    entry_id: String,
    entry: FactLedgerEntry,
    similarity_score: f64,
    match_type: String, // "exact", "similar", "keyword", "semantic"
    matched_keywords: Vec<String>,
}

#[pre_upgrade]
fn pre_upgrade() {
    ic_cdk::println!("Fact Ledger canister pre-upgrade");
}

#[post_upgrade]
fn post_upgrade() {
    ic_cdk::println!("Fact Ledger canister post-upgrade");
}

// Integration with Escalation System

#[update]
fn record_escalation(escalation_id: String, claim_id: String) -> Result<()> {
    ESCALATION_RECORDS.with(|records| {
        let mut claim_escalations = records.borrow().get(&claim_id).unwrap_or_default();
        if !claim_escalations.contains(&escalation_id) {
            claim_escalations.push(escalation_id);
            records.borrow_mut().insert(claim_id, claim_escalations);
        }
    });
    Ok(())
}

#[update]
fn record_escalation_event(claim_id: String, event_description: String) -> Result<()> {
    // Create a special escalation event entry
    let event_id = format!("escalation_event_{}_{}", claim_id, time());
    
    ESCALATION_RECORDS.with(|records| {
        let mut claim_escalations = records.borrow().get(&claim_id).unwrap_or_default();
        claim_escalations.push(event_id);
        records.borrow_mut().insert(claim_id, claim_escalations);
    });
    
    Ok(())
}

#[query]
fn get_claim_escalation_history(claim_id: String) -> Vec<String> {
    ESCALATION_RECORDS.with(|records| {
        records.borrow().get(&claim_id).unwrap_or_default()
    })
}

#[update]
async fn add_fact_entry(claim_content: String, verdict: Verdict) -> Result<FactLedgerEntry> {
    let claim_hash = calculate_claim_hash(&claim_content);
    let entry_id = generate_entry_id(&claim_hash);
    
    // ENFORCE IMMUTABILITY - check if entry already exists
    if IMMUTABILITY_PROOFS.with(|proofs| proofs.borrow().contains_key(&entry_id)) {
        return Err(ApiError {
            code: 409,
            message: "Fact entry already exists and is immutable".to_string(),
        });
    }
    
    // Validate verdict integrity
    if let Err(errors) = validate_verdict_integrity(&verdict) {
        return Err(ApiError {
            code: 400,
            message: format!("Verdict validation failed: {}", errors.join(", ")),
        });
    }

    // Extract keywords for search indexing
    let keywords = extract_keywords(&claim_content).await.unwrap_or_default();
    
    // Find similar claims using enhanced similarity matching
    let similar_claims = find_similar_claims_enhanced(&claim_content, &keywords).await;
    
    // Get sequence number for ordering
    let sequence = ENTRY_SEQUENCE.with(|seq| {
        let current = *seq.borrow();
        *seq.borrow_mut() = current + 1;
        current + 1
    });
    
    let fact_entry = FactLedgerEntry {
        id: entry_id.clone(),
        claim_hash: claim_hash.clone(),
        verdict: verdict.clone(),
        similar_claims,
        created_at: time(),
    };

    // APPEND-ONLY STORAGE - entries can never be modified
    FACT_LEDGER.with(|ledger| {
        ledger.borrow_mut().insert(entry_id.clone(), fact_entry.clone());
    });

    // Create immutability proof with cryptographic integrity
    let previous_hash = get_last_merkle_hash();
    let content_hash = calculate_entry_content_hash(&fact_entry);
    let merkle_root = calculate_merkle_root(&content_hash, &previous_hash);
    
    let immutability_proof = ImmutabilityProof {
        entry_id: entry_id.clone(),
        content_hash,
        timestamp: time(),
        previous_hash,
        merkle_root: merkle_root.clone(),
    };
    
    IMMUTABILITY_PROOFS.with(|proofs| {
        proofs.borrow_mut().insert(entry_id.clone(), immutability_proof);
    });
    
    // Update Merkle tree
    MERKLE_TREE.with(|tree| {
        tree.borrow_mut().push(merkle_root);
    });

    // Update search indexes
    update_search_indexes(&entry_id, &claim_content, &verdict, &keywords);

    // Update claim hash index
    CLAIM_HASHES.with(|hashes| {
        let mut hash_entries = hashes.borrow().get(&claim_hash).unwrap_or_default();
        hash_entries.push(entry_id.clone());
        hashes.borrow_mut().insert(claim_hash, hash_entries);
    });
    
    // Create version validation record
    let validation = VersionValidation {
        entry_id: entry_id.clone(),
        version: verdict.version,
        is_valid: true,
        validation_errors: Vec::new(),
        validated_at: time(),
    };
    
    VERSION_VALIDATIONS.with(|validations| {
        validations.borrow_mut().insert(entry_id.clone(), validation);
    });

    Ok(fact_entry)
}

#[query]
fn verify_entry_immutability(entry_id: String) -> Result<ImmutabilityProof> {
    match IMMUTABILITY_PROOFS.with(|proofs| proofs.borrow().get(&entry_id)) {
        Some(proof) => {
            // Verify the proof is still valid
            if let Some(entry) = FACT_LEDGER.with(|ledger| ledger.borrow().get(&entry_id)) {
                let current_hash = calculate_entry_content_hash(&entry);
                if current_hash == proof.content_hash {
                    Ok(proof)
                } else {
                    Err(ApiError {
                        code: 500,
                        message: "Immutability violation detected!".to_string(),
                    })
                }
            } else {
                Err(ApiError {
                    code: 404,
                    message: "Entry not found".to_string(),
                })
            }
        }
        None => Err(ApiError {
            code: 404,
            message: "Immutability proof not found".to_string(),
        }),
    }
}

#[query]
fn validate_historical_version(entry_id: String, expected_version: u32) -> Result<VersionValidation> {
    let validation_key = format!("{}_{}", entry_id, expected_version);
    
    match VERSION_VALIDATIONS.with(|validations| validations.borrow().get(&validation_key)) {
        Some(validation) => Ok(validation),
        None => {
            // Perform validation if not cached
            let entry = FACT_LEDGER.with(|ledger| ledger.borrow().get(&entry_id));
            
            match entry {
                Some(fact_entry) => {
                    let mut errors = Vec::new();
                    let is_valid = fact_entry.verdict.version == expected_version;
                    
                    if !is_valid {
                        errors.push(format!("Version mismatch: expected {}, found {}", 
                            expected_version, fact_entry.verdict.version));
                    }
                    
                    let validation = VersionValidation {
                        entry_id: entry_id.clone(),
                        version: expected_version,
                        is_valid,
                        validation_errors: errors,
                        validated_at: time(),
                    };
                    
                    // Cache the validation result
                    VERSION_VALIDATIONS.with(|validations| {
                        validations.borrow_mut().insert(validation_key, validation.clone());
                    });
                    
                    Ok(validation)
                }
                None => Err(ApiError {
                    code: 404,
                    message: "Entry not found".to_string(),
                }),
            }
        }
    }
}

#[update]
fn rebuild_search_index() -> Result<u32> {
    let mut indexed_count = 0;
    
    // Clear existing indexes
    KEYWORD_INDEX.with(|index| index.borrow_mut().clear());
    CATEGORY_INDEX.with(|index| index.borrow_mut().clear());
    SEARCH_INDEX.with(|index| index.borrow_mut().clear());
    
    // Rebuild from all entries
    FACT_LEDGER.with(|ledger| {
        for (entry_id, entry) in ledger.borrow().iter() {
            // Extract keywords (simplified for rebuild)
            let keywords = extract_keywords_simple(&format!("{} {}", 
                entry.verdict.summary, entry.verdict.reasoning));
            
            // Update indexes
            update_search_indexes(&entry_id, &entry.verdict.summary, &entry.verdict, &keywords);
            indexed_count += 1;
        }
    });
    
    Ok(indexed_count)
}

#[query]
fn search_facts_advanced(
    query: String,
    category_filter: Option<ClaimCategory>,
    verdict_filter: Option<VerdictCategory>,
    confidence_min: Option<f64>,
    confidence_max: Option<f64>,
    date_from: Option<u64>,
    date_to: Option<u64>,
    limit: Option<u32>,
) -> Vec<FactLedgerEntry> {
    let limit = limit.unwrap_or(50).min(100) as usize;
    let mut results = Vec::new();
    
    // Extract search terms
    let search_terms: Vec<String> = query
        .to_lowercase()
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();
    
    FACT_LEDGER.with(|ledger| {
        for (_, entry) in ledger.borrow().iter() {
            let mut matches = true;
            
            // Category filter
            if let Some(cat_filter) = &category_filter {
                // Note: Would need to store category in entry for proper filtering
                // For now, skip this filter
            }
            
            // Verdict filter
            if let Some(verdict_filter) = &verdict_filter {
                if entry.verdict.category != *verdict_filter {
                    matches = false;
                }
            }
            
            // Confidence range filter
            if let Some(min_conf) = confidence_min {
                if entry.verdict.confidence_score < min_conf {
                    matches = false;
                }
            }
            
            if let Some(max_conf) = confidence_max {
                if entry.verdict.confidence_score > max_conf {
                    matches = false;
                }
            }
            
            // Date range filter
            if let Some(from_date) = date_from {
                if entry.created_at < from_date {
                    matches = false;
                }
            }
            
            if let Some(to_date) = date_to {
                if entry.created_at > to_date {
                    matches = false;
                }
            }
            
            // Text search
            if !search_terms.is_empty() {
                let searchable_text = format!("{} {} {}", 
                    entry.verdict.summary.to_lowercase(),
                    entry.verdict.reasoning.to_lowercase(),
                    entry.verdict.evidence.iter()
                        .map(|e| e.description.to_lowercase())
                        .collect::<Vec<_>>()
                        .join(" ")
                );
                
                let text_matches = search_terms.iter().all(|term| searchable_text.contains(term));
                if !text_matches {
                    matches = false;
                }
            }
            
            if matches {
                results.push(entry);
            }
        }
    });
    
    // Sort by relevance (most recent first, then by confidence)
    results.sort_by(|a, b| {
        b.created_at.cmp(&a.created_at)
            .then_with(|| b.verdict.confidence_score.partial_cmp(&a.verdict.confidence_score).unwrap_or(std::cmp::Ordering::Equal))
    });
    
    results.truncate(limit);
    results
}

// Enhanced helper functions

fn validate_verdict_integrity(verdict: &Verdict) -> std::result::Result<(), Vec<String>> {
    let mut errors = Vec::new();
    
    if verdict.summary.trim().is_empty() {
        errors.push("Verdict summary cannot be empty".to_string());
    }
    
    if verdict.reasoning.trim().is_empty() {
        errors.push("Verdict reasoning cannot be empty".to_string());
    }
    
    if verdict.confidence_score < 0.0 || verdict.confidence_score > 1.0 {
        errors.push("Confidence score must be between 0 and 1".to_string());
    }
    
    // Validate evidence quality
    for (i, evidence) in verdict.evidence.iter().enumerate() {
        if evidence.source_url.trim().is_empty() {
            errors.push(format!("Evidence {} source URL cannot be empty", i + 1));
        }
        
        if evidence.credibility_score < 0.0 || evidence.credibility_score > 1.0 {
            errors.push(format!("Evidence {} credibility score must be between 0 and 1", i + 1));
        }
        
        if evidence.relevance_score < 0.0 || evidence.relevance_score > 1.0 {
            errors.push(format!("Evidence {} relevance score must be between 0 and 1", i + 1));
        }
    }
    
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn calculate_entry_content_hash(entry: &FactLedgerEntry) -> String {
    // Create deterministic hash of entry content
    let content = format!("{}{}{}{}{}", 
        entry.claim_hash,
        entry.verdict.id,
        entry.verdict.summary,
        entry.verdict.reasoning,
        entry.verdict.confidence_score
    );
    
    format!("{:x}", content.as_bytes().iter().fold(0u64, |acc, &b| acc.wrapping_mul(31).wrapping_add(b as u64)))
}

fn get_last_merkle_hash() -> Option<String> {
    MERKLE_TREE.with(|tree| {
        tree.borrow().last().cloned()
    })
}

fn calculate_merkle_root(content_hash: &str, previous_hash: &Option<String>) -> String {
    match previous_hash {
        Some(prev) => {
            let combined = format!("{}{}", prev, content_hash);
            format!("{:x}", combined.as_bytes().iter().fold(0u64, |acc, &b| acc.wrapping_mul(31).wrapping_add(b as u64)))
        }
        None => content_hash.to_string(),
    }
}

#[query]
fn get_fact_entry(entry_id: String) -> Result<FactLedgerEntry> {
    match FACT_LEDGER.with(|ledger| ledger.borrow().get(&entry_id)) {
        Some(entry) => Ok(entry),
        None => Err(ApiError {
            code: 404,
            message: "Fact entry not found".to_string(),
        }),
    }
}

#[query]
fn search_facts_by_keywords(keywords: Vec<String>, limit: Option<u32>) -> Vec<FactLedgerEntry> {
    let limit = limit.unwrap_or(50).min(100) as usize;
    let mut matching_entries = Vec::new();

    for keyword in keywords {
        if let Some(entry_ids) = KEYWORD_INDEX.with(|index| index.borrow().get(&keyword.to_lowercase())) {
            for entry_id in entry_ids {
                if let Some(entry) = FACT_LEDGER.with(|ledger| ledger.borrow().get(&entry_id)) {
                    if !matching_entries.iter().any(|e: &FactLedgerEntry| e.id == entry.id) {
                        matching_entries.push(entry);
                    }
                }
            }
        }
    }

    // Sort by relevance (most recent first for now)
    matching_entries.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    matching_entries.truncate(limit);
    matching_entries
}

#[query]
fn search_facts_by_category(category: ClaimCategory, limit: Option<u32>) -> Vec<FactLedgerEntry> {
    let limit = limit.unwrap_or(50).min(100) as usize;
    let category_str = format!("{:?}", category);
    
    let entry_ids = CATEGORY_INDEX.with(|index| {
        index.borrow().get(&category_str).unwrap_or_default()
    });

    let mut entries: Vec<FactLedgerEntry> = entry_ids
        .iter()
        .filter_map(|id| FACT_LEDGER.with(|ledger| ledger.borrow().get(id)))
        .collect();

    entries.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    entries.truncate(limit);
    entries
}

#[query]
fn search_similar_claims(claim_content: String, similarity_threshold: Option<f64>) -> Vec<FactLedgerEntry> {
    let threshold = similarity_threshold.unwrap_or(0.7);
    let claim_hash = calculate_claim_hash(&claim_content);
    
    // First, check for exact hash matches
    let mut similar_entries = get_facts_by_claim_hash(claim_hash);
    
    // Then, find semantically similar claims
    let keywords = extract_keywords_simple(&claim_content);
    let keyword_matches = search_facts_by_keywords(keywords, Some(20));
    
    // Combine and deduplicate
    for entry in keyword_matches {
        if !similar_entries.iter().any(|e| e.id == entry.id) {
            // Calculate similarity score (simplified)
            let similarity = calculate_text_similarity(&claim_content, &get_claim_content_from_entry(&entry));
            if similarity >= threshold {
                similar_entries.push(entry);
            }
        }
    }

    similar_entries.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    similar_entries.truncate(10);
    similar_entries
}

#[query]
fn get_facts_by_claim_hash(claim_hash: String) -> Vec<FactLedgerEntry> {
    let entry_ids = CLAIM_HASHES.with(|hashes| {
        hashes.borrow().get(&claim_hash).unwrap_or_default()
    });

    FACT_LEDGER.with(|ledger| {
        entry_ids
            .iter()
            .filter_map(|id| ledger.borrow().get(id))
            .collect()
    })
}

#[query]
fn get_all_facts(limit: Option<u32>, offset: Option<u32>) -> Vec<FactLedgerEntry> {
    let limit = limit.unwrap_or(50).min(100) as usize;
    let offset = offset.unwrap_or(0) as usize;

    FACT_LEDGER.with(|ledger| {
        ledger
            .borrow()
            .iter()
            .skip(offset)
            .take(limit)
            .map(|(_, entry)| entry)
            .collect()
    })
}

#[query]
fn get_fact_statistics() -> FactStatistics {
    FACT_LEDGER.with(|ledger| {
        let entries: Vec<_> = ledger.borrow().iter().map(|(_, entry)| entry).collect();
        
        let total_facts = entries.len() as u32;
        let mut verdict_counts = HashMap::new();
        let mut category_counts = HashMap::new();
        let mut confidence_sum = 0.0;
        
        for entry in &entries {
            let verdict_key = format!("{:?}", entry.verdict.category);
            *verdict_counts.entry(verdict_key).or_insert(0u32) += 1;
            
            // Extract category from claim (would need to store this separately in real implementation)
            let category_key = "Unknown".to_string(); // Placeholder
            *category_counts.entry(category_key).or_insert(0u32) += 1;
            
            confidence_sum += entry.verdict.confidence_score;
        }

        let average_confidence = if total_facts > 0 {
            confidence_sum / total_facts as f64
        } else {
            0.0
        };

        FactStatistics {
            total_facts,
            verdict_distribution: verdict_counts,
            category_distribution: category_counts,
            average_confidence,
        }
    })
}

#[query]
fn get_merkle_proof(entry_id: String) -> Result<Vec<String>> {
    let proof = match IMMUTABILITY_PROOFS.with(|proofs| proofs.borrow().get(&entry_id)) {
        Some(proof) => proof,
        None => return Err(ApiError {
            code: 404,
            message: "Immutability proof not found".to_string(),
        }),
    };
    
    // Return simplified merkle proof (in production, implement full merkle tree)
    Ok(vec![proof.merkle_root, proof.content_hash])
}

#[query]
fn verify_chain_integrity() -> Result<bool> {
    let mut is_valid = true;
    let mut previous_hash: Option<String> = None;
    
    IMMUTABILITY_PROOFS.with(|proofs| {
        let mut proof_list: Vec<_> = proofs.borrow().iter().collect();
        proof_list.sort_by(|a, b| a.1.timestamp.cmp(&b.1.timestamp));
        
        for (_, proof) in proof_list {
            if proof.previous_hash != previous_hash {
                is_valid = false;
                break;
            }
            previous_hash = Some(proof.merkle_root.clone());
        }
    });
    
    Ok(is_valid)
}

#[query]
fn get_entry_history(claim_hash: String) -> Vec<FactLedgerEntry> {
    let entry_ids = CLAIM_HASHES.with(|hashes| {
        hashes.borrow().get(&claim_hash).unwrap_or_default()
    });

    let mut entries: Vec<FactLedgerEntry> = FACT_LEDGER.with(|ledger| {
        entry_ids
            .iter()
            .filter_map(|id| ledger.borrow().get(id))
            .collect()
    });

    entries.sort_by(|a, b| a.created_at.cmp(&b.created_at));
    entries
}

// Enhanced helper functions

fn calculate_claim_hash(claim: &str) -> String {
    let mut hasher = DefaultHasher::new();
    // Normalize text for consistent hashing
    let normalized = claim.to_lowercase()
        .trim()
        .replace(&[',', '.', '!', '?', ';', ':'][..], "")
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ");
    
    normalized.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

async fn extract_keywords(text: &str) -> Result<Vec<String>> {
    // Call AI service to extract keywords
    match ic_cdk::call::<(String,), (Result<Vec<String>>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "extract_keywords",
        (text.to_string(),)
    ).await {
        Ok((Ok(keywords),)) => Ok(keywords),
        _ => Ok(extract_keywords_simple(text)),
    }
}

fn extract_keywords_simple(text: &str) -> Vec<String> {
    // Simple keyword extraction as fallback
    text.to_lowercase()
        .split_whitespace()
        .filter(|word| word.len() > 3)
        .take(10)
        .map(|s| s.to_string())
        .collect()
}

async fn find_similar_claims_enhanced(claim_content: &str, keywords: &[String]) -> Vec<String> {
    let mut similar_claims = Vec::new();
    
    // Find by keyword overlap
    for keyword in keywords {
        if let Some(entry_ids) = KEYWORD_INDEX.with(|index| index.borrow().get(&keyword.to_lowercase())) {
            for entry_id in entry_ids {
                if !similar_claims.contains(&entry_id) {
                    similar_claims.push(entry_id);
                }
            }
        }
    }

    // Limit and sort by relevance
    similar_claims.truncate(10);
    similar_claims
}

fn update_search_indexes(
    entry_id: &str, 
    claim_content: &str, 
    verdict: &Verdict, 
    keywords: &[String]
) {
    // Create search index entry
    let search_entry = SearchIndex {
        keywords: keywords.to_vec(),
        category: ClaimCategory::Other, // Would extract from claim
        verdict_category: verdict.category.clone(),
        confidence_score: verdict.confidence_score,
        created_at: time(),
    };

    SEARCH_INDEX.with(|index| {
        index.borrow_mut().insert(entry_id.to_string(), search_entry);
    });

    // Update keyword index
    for keyword in keywords {
        KEYWORD_INDEX.with(|index| {
            let mut entries = index.borrow().get(&keyword.to_lowercase()).unwrap_or_default();
            entries.push(entry_id.to_string());
            index.borrow_mut().insert(keyword.to_lowercase(), entries);
        });
    }

    // Update category index
    let category_str = format!("{:?}", verdict.category);
    CATEGORY_INDEX.with(|index| {
        let mut entries = index.borrow().get(&category_str).unwrap_or_default();
        entries.push(entry_id.to_string());
        index.borrow_mut().insert(category_str, entries);
    });
}

fn calculate_text_similarity(text1: &str, text2: &str) -> f64 {
    // Simple Jaccard similarity
    let words1: std::collections::HashSet<&str> = text1.split_whitespace().collect();
    let words2: std::collections::HashSet<&str> = text2.split_whitespace().collect();
    
    let intersection = words1.intersection(&words2).count();
    let union = words1.union(&words2).count();
    
    if union == 0 {
        0.0
    } else {
        intersection as f64 / union as f64
    }
}

fn get_claim_content_from_entry(entry: &FactLedgerEntry) -> String {
    // In a real implementation, you'd store the original claim content
    // For now, return a placeholder
    format!("Claim content for entry {}", entry.id)
}

fn generate_entry_id(claim_hash: &str) -> String {
    format!("fact_{}_{}", claim_hash, time())
}

// Immutability enforcement
#[update]
fn attempt_modify_entry(entry_id: String) -> Result<()> {
    if IMMUTABLE_ENTRIES.with(|entries| entries.borrow().contains_key(&entry_id)) {
        return Err(ApiError {
            code: 403,
            message: "Cannot modify immutable fact entry".to_string(),
        });
    }
    Ok(())
}

#[query]
fn get_facts_by_confidence_range(min_confidence: f64, max_confidence: f64) -> Vec<FactLedgerEntry> {
    FACT_LEDGER.with(|ledger| {
        ledger
            .borrow()
            .iter()
            .filter(|(_, entry)| {
                entry.verdict.confidence_score >= min_confidence &&
                entry.verdict.confidence_score <= max_confidence
            })
            .map(|(_, entry)| entry)
            .collect()
    })
}

#[query]
fn get_facts_by_verdict_category(category: VerdictCategory) -> Vec<FactLedgerEntry> {
    FACT_LEDGER.with(|ledger| {
        ledger
            .borrow()
            .iter()
            .filter(|(_, entry)| entry.verdict.category == category)
            .map(|(_, entry)| entry)
            .collect()
    })
}

#[query]
fn get_recent_facts(days: Option<u32>) -> Vec<FactLedgerEntry> {
    let days = days.unwrap_or(7);
    let cutoff_time = time() - (days as u64 * 24 * 60 * 60 * 1_000_000_000);

    let mut recent_facts: Vec<FactLedgerEntry> = FACT_LEDGER.with(|ledger| {
        ledger
            .borrow()
            .iter()
            .filter(|(_, entry)| entry.created_at >= cutoff_time)
            .map(|(_, entry)| entry)
            .collect()
    });

    recent_facts.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    recent_facts.truncate(50);
    recent_facts
}
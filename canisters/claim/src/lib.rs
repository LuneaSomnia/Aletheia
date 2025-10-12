use ic_cdk::api::time;
use ic_cdk_macros::{init, post_upgrade, pre_upgrade, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    DefaultMemoryImpl, StableBTreeMap,
};
use shared::{ApiError, Result, Claim, ClaimCategory, ClaimStatus, Verdict, AletheianRank, AssignmentTier};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

type Memory = VirtualMemory<DefaultMemoryImpl>;

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct ClaimAssignment {
    claim_id: String,
    aletheian_id: String,
    tier: AssignmentTier,
    assigned_at: u64,
    deadline: u64,
    auto_assigned: bool,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct ClaimVersion {
    version: u32,
    content_hash: String,
    changes: Vec<String>,
    modified_at: u64,
    modified_by: String,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct ValidationError {
    field: String,
    message: String,
    severity: ValidationSeverity,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
enum ValidationSeverity {
    Warning,
    Error,
    Critical,
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static CLAIMS: RefCell<StableBTreeMap<String, Claim, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))),
        )
    );

    static VERDICTS: RefCell<StableBTreeMap<String, Verdict, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(1))),
        )
    );

    static ASSIGNMENTS: RefCell<StableBTreeMap<String, ClaimAssignment, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(2))),
        )
    );

    static CLAIM_VERSIONS: RefCell<StableBTreeMap<String, Vec<String>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(3))),
        )
    );

    static CLAIM_HISTORY: RefCell<StableBTreeMap<String, Vec<ClaimVersion>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(4))),
        )
    );

    static FLAGGINGS: RefCell<StableBTreeMap<String, shared::FlaggingInfo, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(5))),
        )
    );

    static CONTENT_HASHES: RefCell<StableBTreeMap<String, Vec<String>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(6))),
        )
    );

    static ESCALATION_HOOKS: RefCell<StableBTreeMap<String, Vec<String>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(7))),
        )
    );
}

const INITIAL_DEADLINE: u64 = 10 * 60 * 1_000_000_000; // 10 minutes for initial verification
const ESCALATION_DEADLINE: u64 = 10 * 60 * 1_000_000_000; // 10 minutes for escalations
const FLAGGING_DEADLINE: u64 = 15 * 60 * 1_000_000_000; // 15 minutes for flagging reviews
const MAX_CLAIM_LENGTH: usize = 2000;
const MIN_CLAIM_LENGTH: usize = 10;
const MAX_MEDIA_URLS: usize = 10;

#[init]
fn init() {
    ic_cdk::println!("Claim canister initialized with 3-tier assignment system");
}

#[pre_upgrade]
fn pre_upgrade() {
    ic_cdk::println!("Claim canister pre-upgrade");
}

#[post_upgrade]
fn post_upgrade() {
    ic_cdk::println!("Claim canister post-upgrade");
}

#[update]
fn submit_claim(
    user_id: String,
    content: String,
    source: Option<String>,
    context: Option<String>,
    category: ClaimCategory,
    media_urls: Vec<String>,
) -> Result<Claim> {
    // Enhanced validation
    let validation_errors = validate_claim_comprehensive(&content, &source, &media_urls);
    if !validation_errors.is_empty() {
        let critical_errors: Vec<&ValidationError> = validation_errors
            .iter()
            .filter(|e| matches!(e.severity, ValidationSeverity::Critical | ValidationSeverity::Error))
            .collect();
        
        if !critical_errors.is_empty() {
            return Err(ApiError {
                code: 400,
                message: format!("Validation failed: {}", 
                    critical_errors.iter()
                        .map(|e| format!("{}: {}", e.field, e.message))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            });
        }
    }

    // Check for duplicate content
    let content_hash = calculate_content_hash(&content);
    if let Some(existing_claims) = CONTENT_HASHES.with(|hashes| hashes.borrow().get(&content_hash)) {
        if !existing_claims.is_empty() {
            return Err(ApiError {
                code: 409,
                message: format!("Similar claim already exists. Existing claim IDs: {}", 
                    existing_claims.join(", ")),
            });
        }
    }

    let claim_id = generate_claim_id(&user_id);
    
    // MVP VERSION: Store media URLs directly in canister instead of using IPFS
    // For MVP, we only support text-based claims with optional media URLs (no actual file uploads)
    let validated_media_urls = validate_media_urls_for_mvp(&media_urls);
    
    let claim = Claim {
        id: claim_id.clone(),
        user_id: user_id.clone(),
        content: content.clone(),
        source,
        context,
        category,
        media_urls: validated_media_urls, // Only validated URLs, no actual file storage
        status: ClaimStatus::Submitted,
        created_at: time(),
        assigned_aletheian: None,
        verdict: None,
        flagged: false,
        version: 1,
    };

    CLAIMS.with(|claims| {
        claims.borrow_mut().insert(claim_id.clone(), claim.clone());
    });

    // Initialize version tracking with enhanced history
    let initial_version = ClaimVersion {
        version: 1,
        content_hash: content_hash.clone(),
        changes: vec!["Initial submission".to_string()],
        modified_at: time(),
        modified_by: user_id.clone(),
    };
    
    CLAIM_HISTORY.with(|history| {
        history.borrow_mut().insert(claim_id.clone(), vec![initial_version]);
    });
    
    // Track content hash for duplicate detection
    CONTENT_HASHES.with(|hashes| {
        let mut hash_claims = hashes.borrow().get(&content_hash).unwrap_or_default();
        hash_claims.push(claim_id.clone());
        hashes.borrow_mut().insert(content_hash, hash_claims);
    });

    // Initialize version tracking (legacy)
    CLAIM_VERSIONS.with(|versions| {
        versions.borrow_mut().insert(claim_id.clone(), vec![]);
    });

    // Trigger automatic assignment to tier 1 (initial verification) with 3 Aletheians
    let _ = auto_assign_three_aletheians_for_claim(&claim.id, &claim.category).await;

    Ok(claim)
}

#[update]
fn update_claim_content(
    claim_id: String,
    new_content: String,
    modified_by: String,
    change_reason: String,
) -> Result<Claim> {
    let mut claim = match CLAIMS.with(|claims| claims.borrow().get(&claim_id)) {
        Some(claim) => claim,
        None => return Err(ApiError {
            code: 404,
            message: "Claim not found".to_string(),
        }),
    };
    
    // Only allow updates if claim is not yet assigned
    if claim.status != ClaimStatus::Submitted {
        return Err(ApiError {
            code: 400,
            message: "Cannot modify claim after assignment".to_string(),
        });
    }
    
    // Validate new content
    let validation_errors = validate_claim_comprehensive(&new_content, &claim.source, &claim.media_urls);
    if validation_errors.iter().any(|e| matches!(e.severity, ValidationSeverity::Critical | ValidationSeverity::Error)) {
        return Err(ApiError {
            code: 400,
            message: "Content validation failed".to_string(),
        });
    }
    
    // Update claim
    let old_content = claim.content.clone();
    claim.content = new_content.clone();
    claim.version += 1;
    
    // Create version history entry
    let new_version = ClaimVersion {
        version: claim.version,
        content_hash: calculate_content_hash(&new_content),
        changes: vec![format!("Content updated: {}", change_reason)],
        modified_at: time(),
        modified_by,
    };
    
    CLAIM_HISTORY.with(|history| {
        let mut versions = history.borrow().get(&claim_id).unwrap_or_default();
        versions.push(new_version);
        history.borrow_mut().insert(claim_id.clone(), versions);
    });
    
    CLAIMS.with(|claims| {
        claims.borrow_mut().insert(claim_id, claim.clone());
    });
    
    Ok(claim)
}

#[query]
fn get_claim_history(claim_id: String) -> Result<Vec<ClaimVersion>> {
    match CLAIM_HISTORY.with(|history| history.borrow().get(&claim_id)) {
        Some(versions) => Ok(versions),
        None => Err(ApiError {
            code: 404,
            message: "Claim history not found".to_string(),
        }),
    }
}

#[query]
fn validate_claim_content(content: String) -> Vec<ValidationError> {
    validate_claim_comprehensive(&content, &None, &vec![])
}

#[update]
async fn register_escalation_hook(claim_id: String, escalation_id: String) -> Result<()> {
    ESCALATION_HOOKS.with(|hooks| {
        let mut claim_escalations = hooks.borrow().get(&claim_id).unwrap_or_default();
        if !claim_escalations.contains(&escalation_id) {
            claim_escalations.push(escalation_id);
            hooks.borrow_mut().insert(claim_id, claim_escalations);
        }
    });
    
    Ok(())
}

#[query]
fn get_claim_escalations(claim_id: String) -> Vec<String> {
    ESCALATION_HOOKS.with(|hooks| {
        hooks.borrow().get(&claim_id).unwrap_or_default()
    })
}

#[update]
async fn trigger_escalation_workflow(claim_id: String, escalation_reason: String) -> Result<()> {
    // Update claim status
    let mut claim = match CLAIMS.with(|claims| claims.borrow().get(&claim_id)) {
        Some(claim) => claim,
        None => return Err(ApiError {
            code: 404,
            message: "Claim not found".to_string(),
        }),
    };
    
    claim.status = ClaimStatus::Escalated;
    claim.version += 1;
    
    CLAIMS.with(|claims| {
        claims.borrow_mut().insert(claim_id.clone(), claim);
    });
    
    // Trigger tier 3 assignment
    let _ = auto_assign_claim_tier3(&claim_id, &claim.category).await;
    
    // Notify escalation canister
    let _ = ic_cdk::call::<(String, String), (Result<()>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "handle_claim_escalation",
        (claim_id.clone(), escalation_reason)
    ).await;
    
    Ok(())
}

// Enhanced validation functions
fn validate_claim_comprehensive(
    content: &str,
    source: &Option<String>,
    media_urls: &[String],
) -> Vec<ValidationError> {
    let mut errors = Vec::new();
    
    // Content validation
    if content.trim().is_empty() {
        errors.push(ValidationError {
            field: "content".to_string(),
            message: "Claim content cannot be empty".to_string(),
            severity: ValidationSeverity::Critical,
        });
    } else if content.len() < MIN_CLAIM_LENGTH {
        errors.push(ValidationError {
            field: "content".to_string(),
            message: format!("Claim content must be at least {} characters", MIN_CLAIM_LENGTH),
            severity: ValidationSeverity::Error,
        });
    } else if content.len() > MAX_CLAIM_LENGTH {
        errors.push(ValidationError {
            field: "content".to_string(),
            message: format!("Claim content must be less than {} characters", MAX_CLAIM_LENGTH),
            severity: ValidationSeverity::Error,
        });
    }
    
    // Check for potentially harmful content patterns
    let harmful_patterns = vec!["<script", "javascript:", "data:text/html"];
    for pattern in harmful_patterns {
        if content.to_lowercase().contains(pattern) {
            errors.push(ValidationError {
                field: "content".to_string(),
                message: "Content contains potentially harmful elements".to_string(),
                severity: ValidationSeverity::Critical,
            });
            break;
        }
    }
    
    // Source URL validation
    if let Some(ref url) = source {
        if !is_valid_url(url) {
            errors.push(ValidationError {
                field: "source".to_string(),
                message: "Invalid source URL format".to_string(),
                severity: ValidationSeverity::Error,
            });
        } else if !is_trusted_domain(url) {
            errors.push(ValidationError {
                field: "source".to_string(),
                message: "Source domain may not be reliable".to_string(),
                severity: ValidationSeverity::Warning,
            });
        }
    }
    
    // Media URLs validation
    if media_urls.len() > MAX_MEDIA_URLS {
        errors.push(ValidationError {
            field: "media_urls".to_string(),
            message: format!("Maximum {} media URLs allowed", MAX_MEDIA_URLS),
            severity: ValidationSeverity::Error,
        });
    }
    
    for (index, url) in media_urls.iter().enumerate() {
        if !is_valid_url(url) {
            errors.push(ValidationError {
                field: format!("media_urls[{}]", index),
                message: "Invalid media URL format".to_string(),
                severity: ValidationSeverity::Error,
            });
        }
        
        if !is_supported_media_type(url) {
            errors.push(ValidationError {
                field: format!("media_urls[{}]", index),
                message: "Unsupported media type".to_string(),
                severity: ValidationSeverity::Warning,
            });
        }
    }
    
    errors
}

fn calculate_content_hash(content: &str) -> String {
    // Normalize content for consistent hashing
    let normalized = content
        .to_lowercase()
        .trim()
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ");
    
    // Simple hash implementation
    format!("{:x}", normalized.as_bytes().iter().fold(0u64, |acc, &b| acc.wrapping_mul(31).wrapping_add(b as u64)))
}

fn is_trusted_domain(url: &str) -> bool {
    let trusted_domains = vec![
        "wikipedia.org",
        "reuters.com", 
        "bbc.com",
        "nature.com",
        "science.org",
        "who.int",
        "cdc.gov",
        "nasa.gov",
        "noaa.gov",
    ];
    
    trusted_domains.iter().any(|domain| url.contains(domain))
}

fn is_supported_media_type(url: &str) -> bool {
    let supported_extensions = vec![".jpg", ".jpeg", ".png", ".gif", ".mp4", ".webm", ".pdf"];
    supported_extensions.iter().any(|ext| url.to_lowercase().ends_with(ext))
}

// SOPHISTICATED 3-ALETHEIAN ASSIGNMENT SYSTEM
async fn auto_assign_three_aletheians_for_claim(claim_id: &str, category: &ClaimCategory) -> Result<()> {
    ic_cdk::println!("Auto-assigning 3 Aletheians for claim {} in category {:?}", claim_id, category);
    
    // Call the sophisticated selection system from Aletheian canister
    let selected_aletheians = ic_cdk::call::<(String, shared::ClaimCategory, shared::AssignmentTier, Option<String>), (Result<Vec<String>>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "select_three_aletheians_for_claim",
        (
            claim_id.to_string(),
            category.clone(),
            shared::AssignmentTier::Initial,
            None, // No specific location preference for now
        )
    ).await.map_err(|_| ApiError {
        code: 500,
        message: "Failed to select Aletheians".to_string(),
    })?.0?;

    if selected_aletheians.len() != 3 {
        return Err(ApiError {
            code: 500,
            message: format!("Expected 3 Aletheians, got {}", selected_aletheians.len()),
        });
    }

    ic_cdk::println!("Selected 3 Aletheians: {:?}", selected_aletheians);

    // Create assignments for all 3 Aletheians
    for aletheian_id in selected_aletheians {
        let assignment = ClaimAssignment {
            claim_id: claim_id.to_string(),
            aletheian_id: aletheian_id.clone(),
            tier: AssignmentTier::Initial,
            assigned_at: time(),
            deadline: time() + INITIAL_DEADLINE,
            auto_assigned: true,
        };
        
        ASSIGNMENTS.with(|assignments| {
            assignments.borrow_mut().insert(
                format!("{}_{}", claim_id, aletheian_id), 
                assignment
            );
        });
        
        ic_cdk::println!("Assigned claim {} to Aletheian {}", claim_id, aletheian_id);
    }
    
    // Update claim status to Assigned
    let _ = update_claim_status(claim_id.to_string(), ClaimStatus::Assigned);
    
    Ok(())
}

// Legacy function for backward compatibility
async fn auto_assign_claim_tier1(claim_id: &str, category: &ClaimCategory) -> Result<()> {
    // Redirect to new 3-Aletheian system
    auto_assign_three_aletheians_for_claim(claim_id, category).await
}

async fn select_optimal_aletheian(
    aletheians: &[shared::AletheianProfile], 
    category: &ClaimCategory
) -> Result<String> {
    let mut scored_aletheians = Vec::new();
    
    for aletheian in aletheians {
        let workload_score = calculate_workload_score(&aletheian.user_id).await;
        let expertise_score = calculate_expertise_score(aletheian, category);
        let performance_score = aletheian.accuracy_rate * aletheian.reputation_score / 1000.0;
        
        let total_score = workload_score * 0.4 + expertise_score * 0.3 + performance_score * 0.3;
        scored_aletheians.push((aletheian.user_id.clone(), total_score));
    }
    
    // Sort by score (higher is better)
    scored_aletheians.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    
    scored_aletheians
        .first()
        .map(|(id, _)| id.clone())
        .ok_or(ApiError {
            code: 500,
            message: "No aletheian could be selected".to_string(),
        })
}

async fn calculate_workload_score(aletheian_id: &str) -> f64 {
    let assigned_claims = get_assigned_claims(aletheian_id.to_string());
    let active_count = assigned_claims
        .iter()
        .filter(|claim| matches!(claim.status, ClaimStatus::Assigned | ClaimStatus::InProgress))
        .count();
    
    // Higher score for lower workload (inverted)
    match active_count {
        0 => 1.0,
        1 => 0.8,
        2 => 0.6,
        3 => 0.4,
        4 => 0.2,
        _ => 0.0,
    }
}

fn calculate_expertise_score(aletheian: &shared::AletheianProfile, category: &ClaimCategory) -> f64 {
    let category_str = format!("{:?}", category);
    
    if aletheian.specializations.contains(&category_str) {
        1.0
    } else if aletheian.specializations.contains(&"Other".to_string()) {
        0.5
    } else {

#[query]
fn get_claim(claim_id: String) -> Result<Claim> {
    match CLAIMS.with(|claims| claims.borrow().get(&claim_id)) {
        Some(claim) => Ok(claim),
        None => Err(ApiError {
            code: 404,
            message: "Claim not found".to_string(),
        }),
    }
}

#[update]
fn assign_claim_manual(claim_id: String, aletheian_id: String, tier: AssignmentTier) -> Result<Claim> {
    let mut claim = match CLAIMS.with(|claims| claims.borrow().get(&claim_id)) {
        Some(claim) => claim,
        None => return Err(ApiError {
            code: 404,
            message: "Claim not found".to_string(),
        }),
    };

    // Validate assignment based on tier
    if !can_assign_to_tier(&claim, &tier) {
        return Err(ApiError {
            code: 400,
            message: "Claim cannot be assigned to this tier".to_string(),
        });
    }

    // Verify aletheian is qualified for this tier
    if !is_aletheian_qualified_for_tier(&aletheian_id, &tier, &claim.category).await? {
        return Err(ApiError {
            code: 400,
            message: "Aletheian not qualified for this assignment tier".to_string(),
        });
    }

    claim.assigned_aletheian = Some(aletheian_id.clone());
    claim.status = ClaimStatus::Assigned;

    let deadline = match tier {
        AssignmentTier::Initial => time() + INITIAL_DEADLINE,
        _ => time() + ESCALATION_DEADLINE,
    };

    let assignment = ClaimAssignment {
        claim_id: claim_id.clone(),
        aletheian_id,
        tier,
        assigned_at: time(),
        deadline,
    };

    CLAIMS.with(|claims| {
        claims.borrow_mut().insert(claim_id.clone(), claim.clone());
    });

    ASSIGNMENTS.with(|assignments| {
        assignments.borrow_mut().insert(claim_id, assignment);
    });

    Ok(claim)
}

#[update]
fn update_claim_status(claim_id: String, status: ClaimStatus) -> Result<Claim> {
    let mut claim = match CLAIMS.with(|claims| claims.borrow().get(&claim_id)) {
        Some(claim) => claim,
        None => return Err(ApiError {
            code: 404,
            message: "Claim not found".to_string(),
        }),
    };

    // Validate status transition
    if !is_valid_status_transition(&claim.status, &status) {
        return Err(ApiError {
            code: 400,
            message: "Invalid status transition".to_string(),
        });
    }

    claim.status = status;

    CLAIMS.with(|claims| {
        claims.borrow_mut().insert(claim_id, claim.clone());
    });

    Ok(claim)
}

#[update]
async fn submit_verdict(verdict: Verdict) -> Result<Verdict> {
    // Validate verdict
    if let Err(msg) = validate_verdict(&verdict) {
        return Err(ApiError {
            code: 400,
            message: msg,
        });
    }

    // Update claim with verdict
    let mut claim = match CLAIMS.with(|claims| claims.borrow().get(&verdict.claim_id)) {
        Some(claim) => claim,
        None => return Err(ApiError {
            code: 404,
            message: "Claim not found".to_string(),
        }),
    };

    // Increment version and track changes
    claim.version += 1;
    claim.verdict = Some(verdict.clone());
    claim.status = ClaimStatus::Completed;

    // Store version history
    CLAIM_VERSIONS.with(|versions| {
        if let Some(mut version_list) = versions.borrow().get(&claim.id) {
            version_list.push(verdict.id.clone());
            versions.borrow_mut().insert(claim.id.clone(), version_list);
        }
    });

    CLAIMS.with(|claims| {
        claims.borrow_mut().insert(verdict.claim_id.clone(), claim);
    });

    // Store verdict
    VERDICTS.with(|verdicts| {
        verdicts.borrow_mut().insert(verdict.id.clone(), verdict.clone());
    });

    // Add to fact ledger
    let _ = ic_cdk::call::<(String, Verdict), (Result<()>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "add_fact_entry",
        (claim.content.clone(), verdict.clone())
    ).await;

    // Check if verdict needs peer review (quality assurance)
    if should_trigger_peer_review(&verdict) {
        let _ = trigger_mini_escalation(&verdict.claim_id).await;
    }

    Ok(verdict)
}

#[update]
async fn escalate_claim(claim_id: String, escalation_reason: String) -> Result<Claim> {
    let mut claim = match CLAIMS.with(|claims| claims.borrow().get(&claim_id)) {
        Some(claim) => claim,
        None => return Err(ApiError {
            code: 404,
            message: "Claim not found".to_string(),
        }),
    };

    if claim.status != ClaimStatus::Completed {
        return Err(ApiError {
            code: 400,
            message: "Only completed claims can be escalated".to_string(),
        });
    }

    claim.status = ClaimStatus::Escalated;
    claim.version += 1;

    CLAIMS.with(|claims| {
        claims.borrow_mut().insert(claim_id.clone(), claim.clone());
    });

    // Assign to tier 3 (escalation) aletheian
    let _ = auto_assign_claim_tier3(&claim_id, &claim.category).await;

    Ok(claim)
}

#[update]
fn flag_claim(claim_id: String, flagged: bool, reason: Option<String>) -> Result<Claim> {
    let mut claim = match CLAIMS.with(|claims| claims.borrow().get(&claim_id)) {
        Some(claim) => claim,
        None => return Err(ApiError {
            code: 404,
            message: "Claim not found".to_string(),
        }),
    };

    claim.flagged = flagged;
    if flagged {
        claim.status = ClaimStatus::Flagged;
        claim.version += 1;
    }

    CLAIMS.with(|claims| {
        claims.borrow_mut().insert(claim_id, claim.clone());
    });

    Ok(claim)
}

#[query]
fn get_user_claims(user_id: String) -> Vec<Claim> {
    CLAIMS.with(|claims| {
        claims
            .borrow()
            .iter()
            .filter(|(_, claim)| claim.user_id == user_id)
            .map(|(_, claim)| claim)
            .collect()
    })
}

#[query]
fn get_assigned_claims(aletheian_id: String) -> Vec<Claim> {
    CLAIMS.with(|claims| {
        claims
            .borrow()
            .iter()
            .filter(|(_, claim)| {
                claim.assigned_aletheian.as_ref() == Some(&aletheian_id)
            })
            .map(|(_, claim)| claim)
            .collect()
    })
}

#[query]
fn get_available_claims_for_aletheian(aletheian_id: String) -> Vec<Claim> {
    // Get aletheian profile to determine qualifications
    let aletheian_profile = ic_cdk::call::<(String,), (Result<shared::AletheianProfile>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "get_aletheian_profile",
        (aletheian_id.clone(),)
    ).await;

    let profile = match aletheian_profile {
        Ok((Ok(profile),)) => profile,
        _ => return vec![],
    };

    CLAIMS.with(|claims| {
        claims
            .borrow()
            .iter()
            .filter(|(_, claim)| {
                claim.status == ClaimStatus::Submitted &&
                can_aletheian_handle_claim(&profile, claim)
            })
            .map(|(_, claim)| claim)
            .collect()
    })
}

#[query]
fn get_claims_by_category(category: ClaimCategory) -> Vec<Claim> {
    CLAIMS.with(|claims| {
        claims
            .borrow()
            .iter()
            .filter(|(_, claim)| claim.category == category)
            .map(|(_, claim)| claim)
            .collect()
    })
}

#[query]
fn get_claim_versions(claim_id: String) -> Vec<String> {
    CLAIM_VERSIONS.with(|versions| {
        versions.borrow().get(&claim_id).unwrap_or_default()
    })
}

// 3-Tier Assignment Logic Implementation

async fn auto_assign_claim_tier1(claim_id: &str, category: &ClaimCategory) -> Result<()> {
    // Get available tier 1 aletheians (Apprentice+ with matching specialization)
    let available_aletheians = get_qualified_aletheians_for_tier(
        AssignmentTier::Initial, 
        category
    ).await?;

    if available_aletheians.is_empty() {
        return Err(ApiError {
            code: 503,
            message: "No qualified aletheians available".to_string(),
        });
    }

    // Select aletheian using load balancing
    let selected_aletheian = select_aletheian_by_load(&available_aletheians).await?;
    
    let _ = assign_claim_manual(
        claim_id.to_string(), 
        selected_aletheian, 
        AssignmentTier::Initial
    );

    Ok(())
}

async fn trigger_mini_escalation(claim_id: &str) -> Result<()> {
    ic_cdk::println!("Triggering mini-escalation for claim {}", claim_id);
    
    let category = get_claim_category(claim_id)?;
    
    // Select 3 Senior Aletheians for mini-escalation
    let selected_aletheians = ic_cdk::call::<(String, shared::ClaimCategory, shared::AssignmentTier, Option<String>), (Result<Vec<String>>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "select_three_aletheians_for_claim",
        (
            claim_id.to_string(),
            category,
            shared::AssignmentTier::MiniEscalation,
            None,
        )
    ).await.map_err(|_| ApiError {
        code: 500,
        message: "Failed to select Senior Aletheians for mini-escalation".to_string(),
    })?.0?;

    if selected_aletheians.len() != 3 {
        ic_cdk::println!("Warning: Only {} Senior Aletheians available for mini-escalation", selected_aletheians.len());
        // Continue with available Aletheians if less than 3
    }

    ic_cdk::println!("Selected {} Senior Aletheians for mini-escalation: {:?}", selected_aletheians.len(), selected_aletheians);

    // Create assignments for all selected Aletheians
    for aletheian_id in selected_aletheians {
        let assignment = ClaimAssignment {
            claim_id: claim_id.to_string(),
            aletheian_id: aletheian_id.clone(),
            tier: AssignmentTier::MiniEscalation,
            assigned_at: time(),
            deadline: time() + ESCALATION_DEADLINE,
            auto_assigned: true,
        };
        
        ASSIGNMENTS.with(|assignments| {
            assignments.borrow_mut().insert(
                format!("mini_esc_{}_{}", claim_id, aletheian_id), 
                assignment
            );
        });
        
        ic_cdk::println!("Assigned mini-escalation claim {} to Senior Aletheian {}", claim_id, aletheian_id);
    }
    
    // Update claim status to Escalated
    let _ = update_claim_status(claim_id.to_string(), ClaimStatus::Escalated);
    
    Ok(())
}

async fn auto_assign_claim_tier3(claim_id: &str, category: &ClaimCategory) -> Result<()> {
    ic_cdk::println!("Triggering major escalation for claim {}", claim_id);
    
    // Select 3 Expert Aletheians for major escalation
    let selected_aletheians = ic_cdk::call::<(String, shared::ClaimCategory, shared::AssignmentTier, Option<String>), (Result<Vec<String>>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "select_three_aletheians_for_claim",
        (
            claim_id.to_string(),
            category.clone(),
            shared::AssignmentTier::Escalation,
            None,
        )
    ).await.map_err(|_| ApiError {
        code: 500,
        message: "Failed to select Expert Aletheians for major escalation".to_string(),
    })?.0?;

    if selected_aletheians.len() != 3 {
        ic_cdk::println!("Warning: Only {} Expert Aletheians available for major escalation", selected_aletheians.len());
        // Continue with available Aletheians if less than 3
    }

    ic_cdk::println!("Selected {} Expert Aletheians for major escalation: {:?}", selected_aletheians.len(), selected_aletheians);

    // Create assignments for all selected Aletheians
    for aletheian_id in selected_aletheians {
        let assignment = ClaimAssignment {
            claim_id: claim_id.to_string(),
            aletheian_id: aletheian_id.clone(),
            tier: AssignmentTier::Escalation,
            assigned_at: time(),
            deadline: time() + ESCALATION_DEADLINE,
            auto_assigned: true,
        };
        
        ASSIGNMENTS.with(|assignments| {
            assignments.borrow_mut().insert(
                format!("esc_{}_{}", claim_id, aletheian_id), 
                assignment
            );
        });
        
        ic_cdk::println!("Assigned major escalation claim {} to Expert Aletheian {}", claim_id, aletheian_id);
    }
    
    // Update claim status to Escalated
    let _ = update_claim_status(claim_id.to_string(), ClaimStatus::Escalated);
    
    Ok(())
}

// FLAGGING CLAIM LOGIC - Expert Aletheian Selection
#[update]
async fn flag_claim_verdict(
    claim_id: String,
    user_id: String,
    flag_reason: String,
    suggested_verdict: Option<String>,
    evidence: Option<String>,
) -> Result<String> {
    ic_cdk::println!("Flagging claim {} by user {} with reason: {}", claim_id, user_id, flag_reason);
    
    // Get the claim to determine category
    let claim = get_claim(claim_id.clone())?;
    
    // Select 3 Expert Aletheians with appropriate badges for flagging review
    let selected_experts = ic_cdk::call::<(String, shared::ClaimCategory, shared::AssignmentTier, Option<String>), (Result<Vec<String>>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "select_three_aletheians_for_claim",
        (
            claim_id.clone(),
            claim.category.clone(),
            shared::AssignmentTier::Escalation, // Use escalation tier for expert selection
            None,
        )
    ).await.map_err(|_| ApiError {
        code: 500,
        message: "Failed to select Expert Aletheians for flagging review".to_string(),
    })?.0?;

    if selected_experts.len() != 3 {
        ic_cdk::println!("Warning: Only {} Expert Aletheians available for flagging review", selected_experts.len());
    }

    ic_cdk::println!("Selected {} Expert Aletheians for flagging review: {:?}", selected_experts.len(), selected_experts);

    // Create flagging assignments for all selected Expert Aletheians
    for expert_id in selected_experts {
        let assignment = ClaimAssignment {
            claim_id: claim_id.clone(),
            aletheian_id: expert_id.clone(),
            tier: AssignmentTier::Escalation, // Flagging uses escalation tier
            assigned_at: time(),
            deadline: time() + ESCALATION_DEADLINE,
            auto_assigned: true,
        };
        
        ASSIGNMENTS.with(|assignments| {
            assignments.borrow_mut().insert(
                format!("flag_{}_{}", claim_id, expert_id), 
                assignment
            );
        });
        
        ic_cdk::println!("Assigned flagging review for claim {} to Expert Aletheian {}", claim_id, expert_id);
    }
    
    // Update claim status to Flagged
    let _ = update_claim_status(claim_id.clone(), ClaimStatus::Flagged);
    
    // Store flagging information
    let flagging_info = FlaggingInfo {
        claim_id: claim_id.clone(),
        user_id: user_id.clone(),
        flag_reason,
        suggested_verdict,
        evidence,
        flagged_at: time(),
        status: FlaggingStatus::UnderReview,
        assigned_experts: selected_experts.clone(),
    };
    
    FLAGGINGS.with(|flaggings| {
        flaggings.borrow_mut().insert(claim_id.clone(), flagging_info);
    });
    
    ic_cdk::println!("Flagging review initiated for claim {} with {} Expert Aletheians", claim_id, selected_experts.len());
    
    Ok(format!("Flagging review initiated with {} Expert Aletheians", selected_experts.len()))
}

// TIMER MANAGEMENT AND RP PENALTY SYSTEM
#[update]
async fn check_assignment_timers() -> u32 {
    let current_time = time();
    let mut expired_count = 0;
    
    // Check all assignments for expiration
    let expired_assignments: Vec<(String, ClaimAssignment)> = ASSIGNMENTS.with(|assignments| {
        assignments
            .borrow()
            .iter()
            .filter(|(_, assignment)| assignment.deadline < current_time)
            .map(|(id, assignment)| (id, assignment))
            .collect()
    });
    
    for (assignment_id, assignment) in expired_assignments {
        ic_cdk::println!("Assignment {} expired for Aletheian {}", assignment_id, assignment.aletheian_id);
        
        // Apply RP penalty for failing to complete within time
        let _ = apply_rp_penalty(
            assignment.aletheian_id.clone(),
            -5, // -5 RP for failing to complete within allocated time
            "Failed to complete task within allocated time".to_string(),
        ).await;
        
        // Remove expired assignment
        ASSIGNMENTS.with(|assignments| {
            assignments.borrow_mut().remove(&assignment_id);
        });
        
        // If this was an initial assignment, try to find replacement
        if matches!(assignment.tier, AssignmentTier::Initial) {
            let _ = handle_expired_initial_assignment(&assignment).await;
        }
        
        expired_count += 1;
    }
    
    ic_cdk::println!("Processed {} expired assignments", expired_count);
    expired_count
}

async fn handle_expired_initial_assignment(assignment: &ClaimAssignment) -> Result<()> {
    ic_cdk::println!("Handling expired initial assignment for claim {}", assignment.claim_id);
    
    // Get claim category
    let claim = get_claim(assignment.claim_id.clone())?;
    
    // Try to find replacement Aletheian
    let replacement = ic_cdk::call::<(String, String, shared::ClaimCategory, shared::AssignmentTier), (Result<String>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "replace_declined_aletheian",
        (
            assignment.claim_id.clone(),
            assignment.aletheian_id.clone(),
            claim.category,
            shared::AssignmentTier::Initial,
        )
    ).await.map_err(|_| ApiError {
        code: 500,
        message: "Failed to get replacement Aletheian".to_string(),
    })?.0?;
    
    // Create new assignment for replacement
    let new_assignment = ClaimAssignment {
        claim_id: assignment.claim_id.clone(),
        aletheian_id: replacement.clone(),
        tier: AssignmentTier::Initial,
        assigned_at: time(),
        deadline: time() + INITIAL_DEADLINE,
        auto_assigned: true,
    };
    
    ASSIGNMENTS.with(|assignments| {
        assignments.borrow_mut().insert(
            format!("{}_{}", assignment.claim_id, replacement), 
            new_assignment
        );
    });
    
    ic_cdk::println!("Replaced expired assignment with Aletheian {}", replacement);
    Ok(())
}

// RP PENALTY SYSTEM
async fn apply_rp_penalty(aletheian_id: String, rp_change: i32, reason: String) -> Result<()> {
    ic_cdk::println!("Applying RP penalty to Aletheian {}: {} RP ({})", aletheian_id, rp_change, reason);
    
    // Call Aletheian canister to update RP
    let _ = ic_cdk::call::<(String, i32, String), (Result<()>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "update_rp_points",
        (aletheian_id, rp_change, reason)
    ).await.map_err(|_| ApiError {
        code: 500,
        message: "Failed to update RP points".to_string(),
    })?;
    
    Ok(())
}

// TIMER PAUSING FOR ESCALATIONS
#[update]
async fn pause_timer_for_escalation(claim_id: String) -> Result<()> {
    ic_cdk::println!("Pausing timer for claim {} due to escalation", claim_id);
    
    // Find all assignments for this claim and extend their deadlines
    let current_time = time();
    let extension_time = 30 * 60 * 1_000_000_000; // 30 minutes extension
    
    ASSIGNMENTS.with(|assignments| {
        let mut assignments_map = assignments.borrow_mut();
        for (assignment_id, assignment) in assignments_map.iter_mut() {
            if assignment.claim_id == claim_id {
                assignment.deadline = current_time + extension_time;
                ic_cdk::println!("Extended deadline for assignment {}", assignment_id);
            }
        }
    });
    
    Ok(())
}

#[update]
async fn resume_timer_after_escalation(claim_id: String) -> Result<()> {
    ic_cdk::println!("Resuming timer for claim {} after escalation resolution", claim_id);
    
    // Reset deadlines to normal time limits
    let current_time = time();
    
    ASSIGNMENTS.with(|assignments| {
        let mut assignments_map = assignments.borrow_mut();
        for (assignment_id, assignment) in assignments_map.iter_mut() {
            if assignment.claim_id == claim_id {
                assignment.deadline = current_time + INITIAL_DEADLINE;
                ic_cdk::println!("Reset deadline for assignment {}", assignment_id);
            }
        }
    });
    
    Ok(())
}

async fn get_qualified_aletheians_for_tier(
    tier: AssignmentTier, 
    category: &ClaimCategory
) -> Result<Vec<shared::AletheianProfile>> {
    // Get all approved aletheians
    let aletheians = ic_cdk::call::<(), (Vec<shared::AletheianProfile>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "get_approved_aletheians",
        ()
    ).await.map_err(|_| ApiError {
        code: 500,
        message: "Failed to get aletheians".to_string(),
    })?.0;

    let qualified: Vec<shared::AletheianProfile> = aletheians
        .into_iter()
        .filter(|aletheian| {
            is_qualified_for_tier(aletheian, &tier) &&
            has_specialization(aletheian, category) &&
            !is_aletheian_overloaded(&aletheian.user_id)
        })
        .collect();

    Ok(qualified)
}

async fn select_aletheian_by_load(aletheians: &[shared::AletheianProfile]) -> Result<String> {
    // Get current workload for each aletheian
    let mut workloads = HashMap::new();
    
    for aletheian in aletheians {
        let assigned_claims = get_assigned_claims(aletheian.user_id.clone());
        let active_count = assigned_claims
            .iter()
            .filter(|claim| matches!(claim.status, ClaimStatus::Assigned | ClaimStatus::InProgress))
            .count();
        workloads.insert(&aletheian.user_id, active_count);
    }

    // Select aletheian with lowest workload, breaking ties by reputation
    let selected = aletheians
        .iter()
        .min_by(|a, b| {
            let load_a = workloads.get(&a.user_id).unwrap_or(&0);
            let load_b = workloads.get(&b.user_id).unwrap_or(&0);
            
            load_a.cmp(load_b)
                .then_with(|| b.reputation_score.partial_cmp(&a.reputation_score).unwrap_or(std::cmp::Ordering::Equal))
        })
        .ok_or(ApiError {
            code: 500,
            message: "No aletheian selected".to_string(),
        })?;

    Ok(selected.user_id.clone())
}

async fn select_aletheian_by_expertise(aletheians: &[shared::AletheianProfile], claim_id: &str) -> Result<String> {
    // For escalations, prioritize by expertise and accuracy
    let selected = aletheians
        .iter()
        .max_by(|a, b| {
            a.accuracy_rate.partial_cmp(&b.accuracy_rate)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.reputation_score.partial_cmp(&b.reputation_score).unwrap_or(std::cmp::Ordering::Equal))
        })
        .ok_or(ApiError {
            code: 500,
            message: "No aletheian selected".to_string(),
        })?;

    Ok(selected.user_id.clone())
}

// Helper functions

fn validate_claim_content(content: &str) -> std::result::Result<(), String> {
    if content.trim().is_empty() {
        return Err("Claim content cannot be empty".to_string());
    }
    
    if content.len() < 10 {
        return Err("Claim content must be at least 10 characters".to_string());
    }
    
    if content.len() > 2000 {
        return Err("Claim content must be less than 2000 characters".to_string());
    }
    
    Ok(())
}

fn validate_verdict(verdict: &Verdict) -> std::result::Result<(), String> {
    if verdict.summary.trim().is_empty() {
        return Err("Verdict summary cannot be empty".to_string());
    }
    
    if verdict.reasoning.trim().is_empty() {
        return Err("Verdict reasoning cannot be empty".to_string());
    }
    
    if verdict.confidence_score < 0.0 || verdict.confidence_score > 1.0 {
        return Err("Confidence score must be between 0 and 1".to_string());
    }
    
    Ok(())
}

fn is_valid_url(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

fn is_valid_status_transition(from: &ClaimStatus, to: &ClaimStatus) -> bool {
    match (from, to) {
        (ClaimStatus::Submitted, ClaimStatus::Assigned) => true,
        (ClaimStatus::Assigned, ClaimStatus::InProgress) => true,
        (ClaimStatus::InProgress, ClaimStatus::Completed) => true,
        (ClaimStatus::Completed, ClaimStatus::Escalated) => true,
        (_, ClaimStatus::Flagged) => true, // Can flag at any time
        _ => false,
    }
}

fn can_assign_to_tier(claim: &Claim, tier: &AssignmentTier) -> bool {
    match tier {
        AssignmentTier::Initial => claim.status == ClaimStatus::Submitted,
        AssignmentTier::MiniEscalation => claim.status == ClaimStatus::Completed,
        AssignmentTier::Escalation => claim.status == ClaimStatus::Escalated,
    }
}

fn is_qualified_for_tier(aletheian: &shared::AletheianProfile, tier: &AssignmentTier) -> bool {
    match tier {
        AssignmentTier::Initial => {
            matches!(aletheian.rank, AletheianRank::Apprentice | AletheianRank::Journeyman | AletheianRank::Expert | AletheianRank::Master)
        },
        AssignmentTier::MiniEscalation => {
            matches!(aletheian.rank, AletheianRank::Journeyman | AletheianRank::Expert | AletheianRank::Master)
        },
        AssignmentTier::Escalation => {
            matches!(aletheian.rank, AletheianRank::Expert | AletheianRank::Master)
        },
    }
}

fn has_specialization(aletheian: &shared::AletheianProfile, category: &ClaimCategory) -> bool {
    let category_str = format!("{:?}", category);
    aletheian.specializations.contains(&category_str) || 
    aletheian.specializations.contains(&"Other".to_string())
}

fn is_aletheian_overloaded(aletheian_id: &str) -> bool {
    let assigned_claims = get_assigned_claims(aletheian_id.to_string());
    let active_count = assigned_claims
        .iter()
        .filter(|claim| matches!(claim.status, ClaimStatus::Assigned | ClaimStatus::InProgress))
        .count();
    
    active_count >= 5 // Max 5 active claims per aletheian
}

async fn is_aletheian_qualified_for_tier(
    aletheian_id: &str, 
    tier: &AssignmentTier, 
    category: &ClaimCategory
) -> Result<bool> {
    let aletheian_profile = ic_cdk::call::<(String,), (Result<shared::AletheianProfile>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "get_aletheian_profile",
        (aletheian_id.to_string(),)
    ).await.map_err(|_| ApiError {
        code: 500,
        message: "Failed to get aletheian profile".to_string(),
    })?.0?;

    Ok(is_qualified_for_tier(&aletheian_profile, tier) && 
       has_specialization(&aletheian_profile, category))
}

fn can_aletheian_handle_claim(aletheian: &shared::AletheianProfile, claim: &Claim) -> bool {
    aletheian.is_approved &&
    has_specialization(aletheian, &claim.category) &&
    !is_aletheian_overloaded(&aletheian.user_id)
}

fn should_trigger_peer_review(verdict: &Verdict) -> bool {
    // Trigger peer review for:
    // 1. Low confidence verdicts (< 0.7)
    // 2. Random sampling (10% of all verdicts)
    // 3. Controversial categories
    verdict.confidence_score < 0.7 || 
    (time() % 10 == 0) || // 10% random sampling
    is_controversial_category(&verdict.claim_id)
}

fn is_controversial_category(claim_id: &str) -> bool {
    if let Some(claim) = CLAIMS.with(|claims| claims.borrow().get(claim_id)) {
        matches!(claim.category, ClaimCategory::Politics | ClaimCategory::Health)
    } else {
        false
    }
}

fn get_claim_category(claim_id: &str) -> Result<ClaimCategory> {
    match CLAIMS.with(|claims| claims.borrow().get(claim_id)) {
        Some(claim) => Ok(claim.category),
        None => Err(ApiError {
            code: 404,
            message: "Claim not found".to_string(),
        }),
    }
}

fn generate_claim_id(user_id: &str) -> String {
    format!("claim_{}_{}", user_id, time())
}

// MVP VERSION: Validate media URLs for MVP (only URL validation, no file upload)
fn validate_media_urls_for_mvp(media_urls: &[String]) -> Vec<String> {
    media_urls
        .iter()
        .filter(|url| {
            // Basic URL validation for MVP
            url.starts_with("http://") || url.starts_with("https://")
        })
        .take(5) // Limit to 5 media URLs for MVP
        .cloned()
        .collect()
}
use ic_cdk::api::time;
use ic_cdk_macros::{init, post_upgrade, pre_upgrade, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    DefaultMemoryImpl, StableBTreeMap,
};
use shared::{ApiError, Result, AletheianProfile, AletheianRank, ClaimCategory, AssignmentTier};
use std::cell::RefCell;
use std::collections::HashMap;

type Memory = VirtualMemory<DefaultMemoryImpl>;

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct WorkloadTracker {
    aletheian_id: String,
    active_claims: Vec<String>,
    daily_assignments: u32,
    last_assignment_date: u64,
    max_daily_assignments: u32,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct PenaltyRecord {
    aletheian_id: String,
    penalty_type: PenaltyType,
    reason: String,
    severity: PenaltySeverity,
    applied_at: u64,
    reputation_impact: f64,
    expires_at: Option<u64>,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
enum PenaltyType {
    Warning,
    ReputationDeduction,
    TemporarySuspension,
    WorkloadReduction,
    QualityReview,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
enum PenaltySeverity {
    Minor,
    Moderate,
    Severe,
    Critical,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct AssignmentRequest {
    claim_id: String,
    category: ClaimCategory,
    tier: AssignmentTier,
    required_rank: AletheianRank,
    priority: AssignmentPriority,
    deadline: u64,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
enum AssignmentPriority {
    Low,
    Normal,
    High,
    Urgent,
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static ALETHEIAN_PROFILES: RefCell<StableBTreeMap<String, AletheianProfile, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))),
        )
    );

    static WORKLOAD_TRACKERS: RefCell<StableBTreeMap<String, WorkloadTracker, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(1))),
        )
    );

    static PENALTY_RECORDS: RefCell<StableBTreeMap<String, Vec<PenaltyRecord>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(2))),
        )
    );

    static ASSIGNMENT_QUEUE: RefCell<StableBTreeMap<String, AssignmentRequest, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(3))),
        )
    );
}

const DEFAULT_DAILY_WORKLOAD_CAP: u32 = 5;
const TIER1_DEADLINE_HOURS: u64 = 72;
const TIER2_DEADLINE_HOURS: u64 = 48;
const TIER3_DEADLINE_HOURS: u64 = 48;

#[init]
fn init() {
    ic_cdk::println!("Aletheian canister initialized");
}

#[pre_upgrade]
fn pre_upgrade() {
    ic_cdk::println!("Aletheian canister pre-upgrade");
}

#[post_upgrade]
fn post_upgrade() {
    ic_cdk::println!("Aletheian canister post-upgrade");
}

// 3-Tier Assignment Logic Implementation

#[update]
async fn request_assignment(
    claim_id: String,
    category: ClaimCategory,
    tier: AssignmentTier,
    priority: Option<AssignmentPriority>,
) -> Result<String> {
    let required_rank = match tier {
        AssignmentTier::Initial => AletheianRank::Apprentice,
        AssignmentTier::MiniEscalation => AletheianRank::Journeyman,
        AssignmentTier::Escalation => AletheianRank::Expert,
    };

    let deadline_hours = match tier {
        AssignmentTier::Initial => TIER1_DEADLINE_HOURS,
        AssignmentTier::MiniEscalation => TIER2_DEADLINE_HOURS,
        AssignmentTier::Escalation => TIER3_DEADLINE_HOURS,
    };

    let assignment_request = AssignmentRequest {
        claim_id: claim_id.clone(),
        category,
        tier,
        required_rank,
        priority: priority.unwrap_or(AssignmentPriority::Normal),
        deadline: time() + (deadline_hours * 60 * 60 * 1_000_000_000),
    };

    // Find qualified Aletheians
    let qualified_aletheians = get_qualified_aletheians_for_assignment(&assignment_request).await?;
    
    if qualified_aletheians.is_empty() {
        // Queue the assignment for later
        ASSIGNMENT_QUEUE.with(|queue| {
            queue.borrow_mut().insert(claim_id.clone(), assignment_request);
        });
        
        return Err(ApiError {
            code: 503,
            message: "No qualified Aletheians available - assignment queued".to_string(),
        });
    }

    // Select optimal Aletheian using load balancing and expertise
    let selected_aletheian = select_optimal_aletheian(&qualified_aletheians, &assignment_request).await?;
    
    // Update workload tracker
    update_aletheian_workload(&selected_aletheian, &claim_id, true)?;
    
    Ok(selected_aletheian)
}

async fn get_qualified_aletheians_for_assignment(
    request: &AssignmentRequest,
) -> Result<Vec<AletheianProfile>> {
    let all_aletheians = get_approved_aletheians();
    let category_str = format!("{:?}", request.category);
    
    let qualified: Vec<AletheianProfile> = all_aletheians
        .into_iter()
        .filter(|aletheian| {
            // Check rank requirement
            is_rank_sufficient(&aletheian.rank, &request.required_rank) &&
            // Check specialization
            (aletheian.specializations.contains(&category_str) || 
             aletheian.specializations.contains(&"Other".to_string())) &&
            // Check workload capacity
            !is_aletheian_at_capacity(&aletheian.user_id) &&
            // Check if not suspended
            !is_aletheian_suspended(&aletheian.user_id) &&
            // Check daily workload cap
            !has_exceeded_daily_cap(&aletheian.user_id)
        })
        .collect();

    Ok(qualified)
}

async fn select_optimal_aletheian(
    aletheians: &[AletheianProfile],
    request: &AssignmentRequest,
) -> Result<String> {
    let mut scored_aletheians = Vec::new();
    
    for aletheian in aletheians {
        let workload_score = calculate_workload_score(&aletheian.user_id);
        let expertise_score = calculate_expertise_score(aletheian, &request.category);
        let performance_score = aletheian.accuracy_rate * (aletheian.reputation_score / 1000.0);
        let penalty_score = calculate_penalty_impact(&aletheian.user_id);
        
        let total_score = (workload_score * 0.3) + 
                         (expertise_score * 0.25) + 
                         (performance_score * 0.25) + 
                         (penalty_score * 0.2);
        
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

fn calculate_workload_score(aletheian_id: &str) -> f64 {
    let workload = WORKLOAD_TRACKERS.with(|trackers| {
        trackers.borrow().get(aletheian_id).unwrap_or_else(|| WorkloadTracker {
            aletheian_id: aletheian_id.to_string(),
            active_claims: Vec::new(),
            daily_assignments: 0,
            last_assignment_date: 0,
            max_daily_assignments: DEFAULT_DAILY_WORKLOAD_CAP,
        })
    });
    
    let active_count = workload.active_claims.len();
    let daily_usage = workload.daily_assignments as f64 / workload.max_daily_assignments as f64;
    
    // Higher score for lower workload
    let capacity_score = match active_count {
        0 => 1.0,
        1 => 0.8,
        2 => 0.6,
        3 => 0.4,
        4 => 0.2,
        _ => 0.0,
    };
    
    let daily_score = 1.0 - daily_usage;
    
    (capacity_score + daily_score) / 2.0
}

fn calculate_expertise_score(aletheian: &AletheianProfile, category: &ClaimCategory) -> f64 {
    let category_str = format!("{:?}", category);
    
    if aletheian.specializations.contains(&category_str) {
        1.0
    } else if aletheian.specializations.contains(&"Other".to_string()) {
        0.5
    } else {
        0.1
    }
}

fn calculate_penalty_impact(aletheian_id: &str) -> f64 {
    let penalties = PENALTY_RECORDS.with(|records| {
        records.borrow().get(aletheian_id).unwrap_or_default()
    });
    
    let current_time = time();
    let active_penalties: Vec<&PenaltyRecord> = penalties
        .iter()
        .filter(|p| p.expires_at.map_or(true, |exp| exp > current_time))
        .collect();
    
    if active_penalties.is_empty() {
        return 1.0;
    }
    
    let total_impact: f64 = active_penalties
        .iter()
        .map(|p| match p.severity {
            PenaltySeverity::Minor => 0.1,
            PenaltySeverity::Moderate => 0.25,
            PenaltySeverity::Severe => 0.5,
            PenaltySeverity::Critical => 0.8,
        })
        .sum();
    
    (1.0 - total_impact).max(0.0)
}

// Workload Management

#[update]
fn update_aletheian_workload(
    aletheian_id: &str,
    claim_id: &str,
    add_claim: bool,
) -> Result<()> {
    let mut workload = WORKLOAD_TRACKERS.with(|trackers| {
        trackers.borrow().get(aletheian_id).unwrap_or_else(|| WorkloadTracker {
            aletheian_id: aletheian_id.to_string(),
            active_claims: Vec::new(),
            daily_assignments: 0,
            last_assignment_date: 0,
            max_daily_assignments: DEFAULT_DAILY_WORKLOAD_CAP,
        })
    });
    
    let current_date = time() / (24 * 60 * 60 * 1_000_000_000); // Days since epoch
    let last_date = workload.last_assignment_date / (24 * 60 * 60 * 1_000_000_000);
    
    // Reset daily counter if it's a new day
    if current_date > last_date {
        workload.daily_assignments = 0;
        workload.last_assignment_date = time();
    }
    
    if add_claim {
        if !workload.active_claims.contains(&claim_id.to_string()) {
            workload.active_claims.push(claim_id.to_string());
            workload.daily_assignments += 1;
        }
    } else {
        workload.active_claims.retain(|id| id != claim_id);
    }
    
    WORKLOAD_TRACKERS.with(|trackers| {
        trackers.borrow_mut().insert(aletheian_id.to_string(), workload);
    });
    
    Ok(())
}

#[query]
fn get_aletheian_workload(aletheian_id: String) -> Result<WorkloadTracker> {
    match WORKLOAD_TRACKERS.with(|trackers| trackers.borrow().get(&aletheian_id)) {
        Some(workload) => Ok(workload),
        None => Ok(WorkloadTracker {
            aletheian_id,
            active_claims: Vec::new(),
            daily_assignments: 0,
            last_assignment_date: 0,
            max_daily_assignments: DEFAULT_DAILY_WORKLOAD_CAP,
        }),
    }
}

#[update]
fn set_daily_workload_cap(aletheian_id: String, new_cap: u32) -> Result<()> {
    let mut workload = get_aletheian_workload(aletheian_id.clone())?;
    workload.max_daily_assignments = new_cap.min(10); // Max 10 per day
    
    WORKLOAD_TRACKERS.with(|trackers| {
        trackers.borrow_mut().insert(aletheian_id, workload);
    });
    
    Ok(())
}

// Penalty and Reputation Tracking

#[update]
fn apply_penalty(
    aletheian_id: String,
    penalty_type: PenaltyType,
    reason: String,
    severity: PenaltySeverity,
    duration_hours: Option<u64>,
) -> Result<PenaltyRecord> {
    let reputation_impact = match severity {
        PenaltySeverity::Minor => -5.0,
        PenaltySeverity::Moderate => -15.0,
        PenaltySeverity::Severe => -30.0,
        PenaltySeverity::Critical => -50.0,
    };
    
    let expires_at = duration_hours.map(|hours| time() + (hours * 60 * 60 * 1_000_000_000));
    
    let penalty = PenaltyRecord {
        aletheian_id: aletheian_id.clone(),
        penalty_type,
        reason,
        severity,
        applied_at: time(),
        reputation_impact,
        expires_at,
    };
    
    // Add penalty to records
    PENALTY_RECORDS.with(|records| {
        let mut aletheian_penalties = records.borrow().get(&aletheian_id).unwrap_or_default();
        aletheian_penalties.push(penalty.clone());
        records.borrow_mut().insert(aletheian_id.clone(), aletheian_penalties);
    });
    
    // Apply reputation impact
    let _ = update_reputation(aletheian_id, reputation_impact);
    
    Ok(penalty)
}

#[query]
fn get_aletheian_penalties(aletheian_id: String) -> Vec<PenaltyRecord> {
    PENALTY_RECORDS.with(|records| {
        records.borrow().get(&aletheian_id).unwrap_or_default()
    })
}

#[query]
fn get_active_penalties(aletheian_id: String) -> Vec<PenaltyRecord> {
    let penalties = get_aletheian_penalties(aletheian_id);
    let current_time = time();
    
    penalties
        .into_iter()
        .filter(|p| p.expires_at.map_or(true, |exp| exp > current_time))
        .collect()
}

// Mini-Escalation Flow

#[update]
async fn trigger_mini_escalation(
    claim_id: String,
    original_verdict_confidence: f64,
) -> Result<String> {
    // Trigger conditions for mini-escalation
    let should_escalate = original_verdict_confidence < 0.7 || 
                         (time() % 10 == 0); // 10% random sampling
    
    if !should_escalate {
        return Err(ApiError {
            code: 400,
            message: "Claim does not meet mini-escalation criteria".to_string(),
        });
    }
    
    // Get claim category
    let claim_category = get_claim_category(&claim_id).await?;
    
    // Request tier 2 assignment
    let assigned_aletheian = request_assignment(
        claim_id,
        claim_category,
        AssignmentTier::MiniEscalation,
        Some(AssignmentPriority::High),
    ).await?;
    
    Ok(assigned_aletheian)
}

// Escalation to Admin/Expert

#[update]
async fn escalate_to_expert(
    claim_id: String,
    escalation_reason: String,
) -> Result<String> {
    let claim_category = get_claim_category(&claim_id).await?;
    
    // Request tier 3 assignment
    let assigned_expert = request_assignment(
        claim_id,
        claim_category,
        AssignmentTier::Escalation,
        Some(AssignmentPriority::Urgent),
    ).await?;
    
    // Notify admin canister about escalation
    let _ = ic_cdk::call::<(String, String), (Result<()>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "handle_claim_escalation",
        (claim_id, escalation_reason)
    ).await;
    
    Ok(assigned_expert)
}

// Helper functions

fn is_rank_sufficient(aletheian_rank: &AletheianRank, required_rank: &AletheianRank) -> bool {
    let rank_order = [
        AletheianRank::Novice,
        AletheianRank::Apprentice,
        AletheianRank::Journeyman,
        AletheianRank::Expert,
        AletheianRank::Master,
    ];
    
    let aletheian_level = rank_order.iter().position(|r| r == aletheian_rank).unwrap_or(0);
    let required_level = rank_order.iter().position(|r| r == required_rank).unwrap_or(0);
    
    aletheian_level >= required_level
}

fn is_aletheian_at_capacity(aletheian_id: &str) -> bool {
    let workload = WORKLOAD_TRACKERS.with(|trackers| {
        trackers.borrow().get(aletheian_id)
    });
    
    match workload {
        Some(w) => w.active_claims.len() >= 5, // Max 5 active claims
        None => false,
    }
}

fn is_aletheian_suspended(aletheian_id: &str) -> bool {
    let penalties = get_active_penalties(aletheian_id.to_string());
    penalties.iter().any(|p| matches!(p.penalty_type, PenaltyType::TemporarySuspension))
}

fn has_exceeded_daily_cap(aletheian_id: &str) -> bool {
    let workload = WORKLOAD_TRACKERS.with(|trackers| {
        trackers.borrow().get(aletheian_id)
    });
    
    match workload {
        Some(w) => {
            let current_date = time() / (24 * 60 * 60 * 1_000_000_000);
            let last_date = w.last_assignment_date / (24 * 60 * 60 * 1_000_000_000);
            
            if current_date > last_date {
                false // New day, reset counter
            } else {
                w.daily_assignments >= w.max_daily_assignments
            }
        }
        None => false,
    }
}

async fn get_claim_category(claim_id: &str) -> Result<ClaimCategory> {
    let result = ic_cdk::call::<(String,), (Result<shared::Claim>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "get_claim",
        (claim_id.to_string(),)
    ).await.map_err(|_| ApiError {
        code: 500,
        message: "Failed to get claim".to_string(),
    })?;
    
    match result.0 {
        Ok(claim) => Ok(claim.category),
        Err(e) => Err(e),
    }
}

// Process queued assignments
#[update]
async fn process_assignment_queue() -> u32 {
    let mut processed_count = 0;
    
    let queued_assignments: Vec<(String, AssignmentRequest)> = ASSIGNMENT_QUEUE.with(|queue| {
        queue.borrow().iter().collect()
    });
    
    for (claim_id, request) in queued_assignments {
        match get_qualified_aletheians_for_assignment(&request).await {
            Ok(qualified) if !qualified.is_empty() => {
                if let Ok(selected) = select_optimal_aletheian(&qualified, &request).await {
                    let _ = update_aletheian_workload(&selected, &claim_id, true);
                    
                    // Remove from queue
                    ASSIGNMENT_QUEUE.with(|queue| {
                        queue.borrow_mut().remove(&claim_id);
                    });
                    
                    processed_count += 1;
                }
            }
            _ => continue,
        }
    }
    
    processed_count
}

#[update]
fn create_aletheian_profile(
    user_id: String,
    specializations: Vec<String>,
) -> Result<AletheianProfile> {
    if ALETHEIAN_PROFILES.with(|profiles| profiles.borrow().contains_key(&user_id)) {
        return Err(ApiError {
            code: 409,
            message: "Aletheian profile already exists".to_string(),
        });
    }

    let profile = AletheianProfile {
        user_id: user_id.clone(),
        specializations,
        reputation_score: 0.0,
        total_claims_processed: 0,
        accuracy_rate: 0.0,
        rank: AletheianRank::Novice,
        badges: Vec::new(),
        warnings: 0,
        is_approved: false, // Requires admin approval
        stripe_account_id: None,
    };

    ALETHEIAN_PROFILES.with(|profiles| {
        profiles.borrow_mut().insert(user_id, profile.clone());
    });

    Ok(profile)
}

#[query]
fn get_aletheian_profile(user_id: String) -> Result<AletheianProfile> {
    match ALETHEIAN_PROFILES.with(|profiles| profiles.borrow().get(&user_id)) {
        Some(profile) => Ok(profile),
        None => Err(ApiError {
            code: 404,
            message: "Aletheian profile not found".to_string(),
        }),
    }
}

#[update]
fn update_aletheian_profile(profile: AletheianProfile) -> Result<AletheianProfile> {
    if !ALETHEIAN_PROFILES.with(|profiles| profiles.borrow().contains_key(&profile.user_id)) {
        return Err(ApiError {
            code: 404,
            message: "Aletheian profile not found".to_string(),
        });
    }

    ALETHEIAN_PROFILES.with(|profiles| {
        profiles.borrow_mut().insert(profile.user_id.clone(), profile.clone());
    });

    Ok(profile)
}

#[update]
fn approve_aletheian(user_id: String, approved: bool) -> Result<AletheianProfile> {
    let mut profile = match ALETHEIAN_PROFILES.with(|profiles| profiles.borrow().get(&user_id)) {
        Some(profile) => profile,
        None => return Err(ApiError {
            code: 404,
            message: "Aletheian profile not found".to_string(),
        }),
    };

    profile.is_approved = approved;

    ALETHEIAN_PROFILES.with(|profiles| {
        profiles.borrow_mut().insert(user_id, profile.clone());
    });

    Ok(profile)
}

#[update]
fn update_reputation(user_id: String, score_delta: f64) -> Result<AletheianProfile> {
    let mut profile = match ALETHEIAN_PROFILES.with(|profiles| profiles.borrow().get(&user_id)) {
        Some(profile) => profile,
        None => return Err(ApiError {
            code: 404,
            message: "Aletheian profile not found".to_string(),
        }),
    };

    profile.reputation_score += score_delta;
    profile.total_claims_processed += 1;
    
    // Update rank based on reputation score
    profile.rank = calculate_rank(profile.reputation_score);

    ALETHEIAN_PROFILES.with(|profiles| {
        profiles.borrow_mut().insert(user_id, profile.clone());
    });

    Ok(profile)
}

#[update]
fn add_warning(user_id: String) -> Result<AletheianProfile> {
    let mut profile = match ALETHEIAN_PROFILES.with(|profiles| profiles.borrow().get(&user_id)) {
        Some(profile) => profile,
        None => return Err(ApiError {
            code: 404,
            message: "Aletheian profile not found".to_string(),
        }),
    };

    profile.warnings += 1;

    ALETHEIAN_PROFILES.with(|profiles| {
        profiles.borrow_mut().insert(user_id, profile.clone());
    });

    Ok(profile)
}

#[update]
fn add_badge(user_id: String, badge: String) -> Result<AletheianProfile> {
    let mut profile = match ALETHEIAN_PROFILES.with(|profiles| profiles.borrow().get(&user_id)) {
        Some(profile) => profile,
        None => return Err(ApiError {
            code: 404,
            message: "Aletheian profile not found".to_string(),
        }),
    };

    if !profile.badges.contains(&badge) {
        profile.badges.push(badge);
    }

    ALETHEIAN_PROFILES.with(|profiles| {
        profiles.borrow_mut().insert(user_id, profile.clone());
    });

    Ok(profile)
}

#[query]
fn get_approved_aletheians() -> Vec<AletheianProfile> {
    ALETHEIAN_PROFILES.with(|profiles| {
        profiles
            .borrow()
            .iter()
            .filter(|(_, profile)| profile.is_approved)
            .map(|(_, profile)| profile)
            .collect()
    })
}

#[query]
fn get_pending_aletheians() -> Vec<AletheianProfile> {
    ALETHEIAN_PROFILES.with(|profiles| {
        profiles
            .borrow()
            .iter()
            .filter(|(_, profile)| !profile.is_approved)
            .map(|(_, profile)| profile)
            .collect()
    })
}

fn calculate_rank(reputation_score: f64) -> AletheianRank {
    match reputation_score {
        score if score >= 1000.0 => AletheianRank::Master,
        score if score >= 500.0 => AletheianRank::Expert,
        score if score >= 200.0 => AletheianRank::Journeyman,
        score if score >= 50.0 => AletheianRank::Apprentice,
        _ => AletheianRank::Novice,
    }
}
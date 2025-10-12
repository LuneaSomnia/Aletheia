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
        AssignmentTier::Initial => AletheianRank::Junior, // MVP: All ranks can handle text claims
        AssignmentTier::MiniEscalation => AletheianRank::Senior,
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

// SOPHISTICATED 3-ALETHEIAN SELECTION SYSTEM
// Based on the detailed requirements from the description

#[update]
async fn select_three_aletheians_for_claim(
    claim_id: String,
    category: ClaimCategory,
    tier: AssignmentTier,
    claim_location: Option<String>,
) -> Result<Vec<String>> {
    ic_cdk::println!("Selecting 3 Aletheians for claim {} with tier {:?}", claim_id, tier);
    
    let criteria = build_selection_criteria(&tier, &category, claim_location).await;
    let available_aletheians = get_qualified_aletheians_for_criteria(&criteria).await?;
    
    if available_aletheians.len() < 3 {
        return Err(ApiError {
            code: 503,
            message: format!("Insufficient qualified Aletheians available. Found {}, need 3", available_aletheians.len()),
        });
    }
    
    // Implement the sophisticated selection logic from the description
    let selected_aletheians = select_optimal_three_aletheians(&available_aletheians, &criteria, &claim_id).await?;
    
    ic_cdk::println!("Selected Aletheians: {:?}", selected_aletheians);
    Ok(selected_aletheians)
}

async fn build_selection_criteria(
    tier: &AssignmentTier,
    category: &ClaimCategory,
    claim_location: Option<String>,
) -> shared::AletheianSelectionCriteria {
    match tier {
        AssignmentTier::Initial => {
            // Initial verification: 1 from geographical area, 2 from different locations
            shared::AletheianSelectionCriteria {
                required_rank: None, // MVP: All ranks can handle text claims
                preferred_location: claim_location.clone(),
                exclude_locations: Vec::new(),
                require_expertise_badge: None,
                max_workload: 3, // Maximum 3 active claims
                min_accuracy_rate: 0.6,
                exclude_currently_working: false,
            }
        },
        AssignmentTier::MiniEscalation => {
            // Mini-escalation: Senior Aletheians with expertise badges
            shared::AletheianSelectionCriteria {
                required_rank: Some(shared::AletheianRank::Senior),
                preferred_location: None,
                exclude_locations: Vec::new(),
                require_expertise_badge: Some(format!("{:?}", category)),
                max_workload: 2,
                min_accuracy_rate: 0.8,
                exclude_currently_working: false,
            }
        },
        AssignmentTier::Escalation => {
            // Major escalation: Expert Aletheians with specific expertise
            shared::AletheianSelectionCriteria {
                required_rank: Some(shared::AletheianRank::Expert),
                preferred_location: None,
                exclude_locations: Vec::new(),
                require_expertise_badge: Some(format!("{:?}", category)),
                max_workload: 1,
                min_accuracy_rate: 0.9,
                exclude_currently_working: false,
            }
        }
    }
}

async fn get_qualified_aletheians_for_criteria(
    criteria: &shared::AletheianSelectionCriteria,
) -> Result<Vec<shared::AletheianProfile>> {
    let all_profiles: Vec<shared::AletheianProfile> = ALETHEIAN_PROFILES.with(|profiles| {
        profiles.borrow().iter().map(|(_, profile)| profile).collect()
    });
    
    let qualified: Vec<shared::AletheianProfile> = all_profiles
        .into_iter()
        .filter(|profile| {
            // Basic qualification checks
            profile.is_approved &&
            profile.is_online &&
            profile.warnings < 5 &&
            profile.accuracy_rate >= criteria.min_accuracy_rate &&
            profile.daily_claims_assigned < profile.daily_max_claims &&
            profile.daily_claims_assigned <= criteria.max_workload
        })
        .filter(|profile| {
            // Rank requirement
            if let Some(required_rank) = &criteria.required_rank {
                is_rank_sufficient(&profile.rank, required_rank)
            } else {
                true
            }
        })
        .filter(|profile| {
            // Expertise badge requirement
            if let Some(required_badge) = &criteria.require_expertise_badge {
                profile.expertise_badges.contains(required_badge) ||
                profile.specializations.iter().any(|spec| spec == required_badge)
            } else {
                true
            }
        })
        .filter(|profile| {
            // Location filtering
            if !criteria.exclude_locations.is_empty() {
                !criteria.exclude_locations.contains(&profile.location)
            } else {
                true
            }
        })
        .filter(|profile| {
            // Currently working filter
            if criteria.exclude_currently_working {
                !profile.is_currently_working
            } else {
                true
            }
        })
        .collect();
    
    Ok(qualified)
}

async fn select_optimal_three_aletheians(
    available_aletheians: &[shared::AletheianProfile],
    criteria: &shared::AletheianSelectionCriteria,
    claim_id: &str,
) -> Result<Vec<String>> {
    let mut selected = Vec::new();
    let mut remaining_aletheians = available_aletheians.to_vec();
    
    // Strategy: 1 from geographical area (if applicable), 2 from different locations for objectivity
    if let Some(preferred_location) = &criteria.preferred_location {
        // First: Try to select one from the geographical area
        if let Some(local_aletheian) = find_best_aletheian_in_location(&remaining_aletheians, preferred_location) {
            selected.push(local_aletheian.user_id.clone());
            remaining_aletheians.retain(|a| a.user_id != local_aletheian.user_id);
            ic_cdk::println!("Selected local Aletheian: {} from {}", local_aletheian.user_id, local_aletheian.location);
        }
    }
    
    // Select remaining Aletheians from different locations for objectivity
    while selected.len() < 3 && !remaining_aletheians.is_empty() {
        let best_aletheian = select_best_remaining_aletheian(&remaining_aletheians, &selected, criteria);
        selected.push(best_aletheian.user_id.clone());
        remaining_aletheians.retain(|a| a.user_id != best_aletheian.user_id);
        ic_cdk::println!("Selected Aletheian: {} from {}", best_aletheian.user_id, best_aletheian.location);
    }
    
    if selected.len() != 3 {
        return Err(ApiError {
            code: 500,
            message: "Failed to select exactly 3 Aletheians".to_string(),
        });
    }
    
    Ok(selected)
}

fn find_best_aletheian_in_location(
    aletheians: &[shared::AletheianProfile],
    location: &str,
) -> Option<&shared::AletheianProfile> {
    aletheians
        .iter()
        .filter(|a| a.location == location)
        .max_by(|a, b| {
            // Prioritize by accuracy, then reputation, then lower workload
            a.accuracy_rate.partial_cmp(&b.accuracy_rate)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| b.reputation_score.partial_cmp(&a.reputation_score).unwrap_or(std::cmp::Ordering::Equal))
                .then_with(|| a.daily_claims_assigned.cmp(&b.daily_claims_assigned))
        })
}

fn select_best_remaining_aletheian(
    aletheians: &[shared::AletheianProfile],
    already_selected: &[String],
    criteria: &shared::AletheianSelectionCriteria,
) -> &shared::AletheianProfile {
    aletheians
        .iter()
        .filter(|a| !already_selected.contains(&a.user_id))
        .max_by(|a, b| {
            // Multi-factor scoring system
            let score_a = calculate_aletheian_selection_score(a, criteria);
            let score_b = calculate_aletheian_selection_score(b, criteria);
            score_a.partial_cmp(&score_b).unwrap_or(std::cmp::Ordering::Equal)
        })
        .expect("At least one Aletheian should be available")
}

fn calculate_aletheian_selection_score(
    aletheian: &shared::AletheianProfile,
    criteria: &shared::AletheianSelectionCriteria,
) -> f64 {
    let mut score = 0.0;
    
    // Accuracy rate (40% weight)
    score += aletheian.accuracy_rate * 0.4;
    
    // Reputation score (25% weight)
    score += (aletheian.reputation_score / 1000.0) * 0.25;
    
    // Workload balance (20% weight) - lower workload = higher score
    let workload_ratio = aletheian.daily_claims_assigned as f64 / aletheian.daily_max_claims as f64;
    score += (1.0 - workload_ratio) * 0.2;
    
    // Expertise bonus (10% weight)
    if let Some(required_badge) = &criteria.require_expertise_badge {
        if aletheian.expertise_badges.contains(required_badge) {
            score += 0.1;
        }
    }
    
    // RP points bonus (5% weight)
    score += (aletheian.rp_points as f64 / 5000.0) * 0.05;
    
    score
}

// REPLACEMENT LOGIC FOR DECLINED CLAIMS
#[update]
async fn replace_declined_aletheian(
    claim_id: String,
    declined_aletheian_id: String,
    category: ClaimCategory,
    tier: AssignmentTier,
) -> Result<String> {
    ic_cdk::println!("Replacing declined Aletheian {} for claim {}", declined_aletheian_id, claim_id);
    
    // Get current assignments for this claim
    let current_assignments = get_claim_assignments(&claim_id).await?;
    let excluded_ids: Vec<String> = current_assignments
        .iter()
        .map(|a| a.aletheian_id.clone())
        .collect();
    
    // Build criteria excluding already assigned Aletheians
    let mut criteria = build_selection_criteria(&tier, &category, None).await;
    
    // Find a replacement Aletheian
    let available_aletheians = get_qualified_aletheians_for_criteria(&criteria).await?;
    let available_aletheians: Vec<shared::AletheianProfile> = available_aletheians
        .into_iter()
        .filter(|a| !excluded_ids.contains(&a.user_id))
        .collect();
    
    if available_aletheians.is_empty() {
        return Err(ApiError {
            code: 503,
            message: "No replacement Aletheians available".to_string(),
        });
    }
    
    let replacement = select_best_remaining_aletheian(&available_aletheians, &excluded_ids, &criteria);
    
    ic_cdk::println!("Selected replacement Aletheian: {}", replacement.user_id);
    Ok(replacement.user_id.clone())
}

async fn get_claim_assignments(claim_id: &str) -> Result<Vec<shared::ClaimAssignment>> {
    // This would typically query the claim canister for current assignments
    // For now, return empty vector as placeholder
    Ok(Vec::new())
}

fn is_rank_sufficient(aletheian_rank: &shared::AletheianRank, required_rank: &shared::AletheianRank) -> bool {
    let rank_order = [
        shared::AletheianRank::Junior,    // 0 - 749 RP
        shared::AletheianRank::Senior,    // 750 - 1999 RP 
        shared::AletheianRank::Expert,    // 2000 - 4999 RP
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
        rank: AletheianRank::Junior,
        badges: Vec::new(),
        warnings: 0,
        is_approved: false, // Requires admin approval
        stripe_account_id: None,
        // New fields for sophisticated selection
        location: "Unknown".to_string(),
        is_online: false,
        daily_max_claims: 10,
        daily_claims_assigned: 0,
        last_assignment_date: 0,
        is_currently_working: false,
        current_claim_id: None,
        expertise_badges: Vec::new(),
        rp_points: 0,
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
    
    // Update rank based on RP points
    profile.rank = calculate_rank(profile.rp_points);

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

fn calculate_rank(rp_points: u32) -> shared::AletheianRank {
    match rp_points {
        points if points >= 2000 => shared::AletheianRank::Expert,    // 2000 - 4999 RP
        points if points >= 750 => shared::AletheianRank::Senior,    // 750 - 1999 RP 
        _ => shared::AletheianRank::Junior,                          // 0 - 749 RP
    }
}

// RP POINTS MANAGEMENT SYSTEM
#[update]
fn update_rp_points(aletheian_id: String, rp_change: i32, reason: String) -> Result<()> {
    ic_cdk::println!("Updating RP for Aletheian {}: {} RP ({})", aletheian_id, rp_change, reason);
    
    let mut profile = match ALETHEIAN_PROFILES.with(|profiles| profiles.borrow().get(&aletheian_id)) {
        Some(profile) => profile,
        None => return Err(ApiError {
            code: 404,
            message: "Aletheian profile not found".to_string(),
        }),
    };

    // Apply RP change (ensure it doesn't go below 0)
    let new_rp = if rp_change < 0 {
        profile.rp_points.saturating_sub(rp_change.abs() as u32)
    } else {
        profile.rp_points + (rp_change as u32)
    };
    
    let old_rank = profile.rank.clone();
    profile.rp_points = new_rp;
    profile.rank = calculate_rank(profile.rp_points);
    
    // Log rank changes
    if old_rank != profile.rank {
        ic_cdk::println!("Aletheian {} promoted from {:?} to {:?} ({} RP)", 
                        aletheian_id, old_rank, profile.rank, profile.rp_points);
    }
    
    // Store updated profile
    ALETHEIAN_PROFILES.with(|profiles| {
        profiles.borrow_mut().insert(aletheian_id.clone(), profile);
    });
    
    // Log RP change
    ic_cdk::println!("RP updated for Aletheian {}: {} -> {} ({})", 
                    aletheian_id, profile.rp_points - (rp_change.abs() as u32), 
                    profile.rp_points, reason);
    
    Ok(())
}

// RP REWARD SYSTEM FOR CLAIM VERIFICATION
#[update]
fn award_claim_verification_rp(
    aletheian_id: String,
    claim_complexity: String,
    verification_successful: bool,
    speed_bonus: bool,
    escalation_type: Option<String>,
) -> Result<i32> {
    let mut total_rp = 0;
    
    // Base RP for successful verification
    if verification_successful {
        total_rp += 5; // +5 RP for text-based claims (MVP)
    }
    
    // Complexity bonus
    match claim_complexity.as_str() {
        "Low" => total_rp += 0,    // +0 RP
        "Medium" => total_rp += 5, // +5 RP
        "High" => total_rp += 10,  // +10 RP
        _ => total_rp += 0,
    }
    
    // Speed bonus (finishing within time frame)
    if speed_bonus {
        total_rp += 3; // +3 RP
    }
    
    // Accuracy bonus (if no escalation needed)
    if verification_successful && escalation_type.is_none() {
        total_rp += 5; // +5 RP
    }
    
    // Escalation bonuses
    if let Some(esc_type) = escalation_type {
        match esc_type.as_str() {
            "mini_escalation" => total_rp += 5,  // +5 RP for mini-escalation
            "major_escalation" => total_rp += 10, // +10 RP for major escalation
            _ => {}
        }
    }
    
    // Apply RP change
    let reason = format!("Claim verification: {} complexity, speed bonus: {}, escalation: {:?}", 
                        claim_complexity, speed_bonus, escalation_type);
    
    let _ = update_rp_points(aletheian_id, total_rp, reason);
    
    Ok(total_rp)
}

// RP PENALTY SYSTEM
#[update]
fn apply_rp_penalty(
    aletheian_id: String,
    penalty_type: String,
    severity: String,
) -> Result<i32> {
    let penalty_rp = match (penalty_type.as_str(), severity.as_str()) {
        ("incorrect_verification", _) => -20, // -20 RP
        ("warning", _) => -5,                 // -5 RP per warning
        ("timeout", _) => -5,                 // -5 RP for timeout
        ("escalation_caused", "minor") => -3, // -3 RP for causing mini-escalation
        ("escalation_caused", "major") => -5, // -5 RP for causing major escalation
        _ => 0,
    };
    
    let reason = format!("Penalty: {} ({})", penalty_type, severity);
    let _ = update_rp_points(aletheian_id, penalty_rp, reason);
    
    Ok(penalty_rp)
}

// WARNING SYSTEM
#[update]
fn add_warning_with_rp_penalty(aletheian_id: String, reason: String) -> Result<()> {
    let mut profile = match ALETHEIAN_PROFILES.with(|profiles| profiles.borrow().get(&aletheian_id)) {
        Some(profile) => profile,
        None => return Err(ApiError {
            code: 404,
            message: "Aletheian profile not found".to_string(),
        }),
    };

    profile.warnings += 1;
    
    // Apply RP penalty for warning
    let _ = update_rp_points(aletheian_id.clone(), -5, format!("Warning: {}", reason));
    
    // Check if Aletheian should be flagged for admin review (5 warnings)
    if profile.warnings >= 5 {
        ic_cdk::println!("Aletheian {} has reached 5 warnings - flagging for admin review", aletheian_id);
        // TODO: Notify admin canister
    }
    
    // Store updated profile
    ALETHEIAN_PROFILES.with(|profiles| {
        profiles.borrow_mut().insert(aletheian_id, profile);
    });
    
    Ok(())
}
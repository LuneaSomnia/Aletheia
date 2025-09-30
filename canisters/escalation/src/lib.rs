use ic_cdk::api::time;
use ic_cdk_macros::{init, post_upgrade, pre_upgrade, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    DefaultMemoryImpl, StableBTreeMap,
};
use shared::{ApiError, Result, Escalation, EscalationReason, EscalationStatus, AssignmentTier};
use std::cell::RefCell;

type Memory = VirtualMemory<DefaultMemoryImpl>;

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct EscalationStage {
    stage_id: String,
    escalation_id: String,
    stage_type: StageType,
    assigned_to: Option<String>,
    started_at: u64,
    deadline: u64,
    completed_at: Option<u64>,
    status: StageStatus,
    notes: Option<String>,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
enum StageType {
    InitialReview,
    PeerReview,
    ExpertReview,
    AdminReview,
    FinalResolution,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
enum StageStatus {
    Pending,
    Active,
    Completed,
    Overdue,
    Skipped,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct EscalationTimer {
    escalation_id: String,
    stage_id: String,
    deadline: u64,
    warning_sent: bool,
    overdue_actions_taken: bool,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct EscalationMetrics {
    total_escalations: u32,
    resolved_escalations: u32,
    dismissed_escalations: u32,
    average_resolution_time: u64,
    escalation_rate: f64,
    overdue_escalations: u32,
    auto_resolved_escalations: u32,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct EscalationResponse {
    escalation_id: String,
    responder_id: String,
    response_type: ResponseType,
    content: String,
    created_at: u64,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
enum ResponseType {
    AletheianResponse,
    AdminResponse,
    SystemResponse,
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static ESCALATIONS: RefCell<StableBTreeMap<String, Escalation, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))),
        )
    );

    static ESCALATION_RESPONSES: RefCell<StableBTreeMap<String, Vec<EscalationResponse>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(1))),
        )
    );

    static ESCALATION_ASSIGNMENTS: RefCell<StableBTreeMap<String, String, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(2))),
        )
    );

    static ESCALATION_STAGES: RefCell<StableBTreeMap<String, Vec<EscalationStage>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(3))),
        )
    );

    static ESCALATION_TIMERS: RefCell<StableBTreeMap<String, Vec<EscalationTimer>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(4))),
        )
    );
}

const ESCALATION_AUTO_DISMISS_TIME: u64 = 30 * 24 * 60 * 60 * 1_000_000_000; // 30 days
const STAGE_WARNING_TIME: u64 = 12 * 60 * 60 * 1_000_000_000; // 12 hours before deadline
const PEER_REVIEW_DEADLINE: u64 = 48 * 60 * 60 * 1_000_000_000; // 48 hours
const EXPERT_REVIEW_DEADLINE: u64 = 48 * 60 * 60 * 1_000_000_000; // 48 hours
const ADMIN_REVIEW_DEADLINE: u64 = 72 * 60 * 60 * 1_000_000_000; // 72 hours

#[init]
fn init() {
    ic_cdk::println!("Escalation canister initialized with enhanced workflow management");
}

#[pre_upgrade]
fn pre_upgrade() {
    ic_cdk::println!("Escalation canister pre-upgrade");
}

#[post_upgrade]
fn post_upgrade() {
    ic_cdk::println!("Escalation canister post-upgrade");
}

// Multi-Stage Escalation Chain Implementation

#[update]
async fn create_escalation(
    claim_id: String,
    escalated_by: String,
    reason: EscalationReason,
    description: String,
) -> Result<Escalation> {
    // Validate escalation request
    if description.trim().is_empty() {
        return Err(ApiError {
            code: 400,
            message: "Escalation description cannot be empty".to_string(),
        });
    }

    // Check if claim exists and is completed
    let claim = ic_cdk::call::<(String,), (Result<shared::Claim>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "get_claim",
        (claim_id.clone(),)
    ).await.map_err(|_| ApiError {
        code: 500,
        message: "Failed to verify claim".to_string(),
    })?.0?;

    if claim.status != shared::ClaimStatus::Completed {
        return Err(ApiError {
            code: 400,
            message: "Only completed claims can be escalated".to_string(),
        });
    }

    // Check for existing escalations
    let existing_escalations = get_claim_escalations(claim_id.clone());
    if existing_escalations.iter().any(|e| e.status == EscalationStatus::Open) {
        return Err(ApiError {
            code: 409,
            message: "An open escalation already exists for this claim".to_string(),
        });
    }

    let escalation_id = generate_escalation_id(&claim_id);
    
    let escalation = Escalation {
        id: escalation_id.clone(),
        claim_id: claim_id.clone(),
        escalated_by,
        reason,
        description,
        status: EscalationStatus::Open,
        created_at: time(),
        resolved_at: None,
        resolution: None,
    };

    ESCALATIONS.with(|escalations| {
        escalations.borrow_mut().insert(escalation_id.clone(), escalation.clone());
    });

    // Initialize multi-stage escalation chain
    let _ = initialize_escalation_stages(&escalation_id, &reason).await;

    // Update claim status to escalated
    let _ = ic_cdk::call::<(String, shared::ClaimStatus), (Result<shared::Claim>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "update_claim_status",
        (claim_id, shared::ClaimStatus::Escalated)
    ).await;

    // Add to fact ledger for tracking
    let _ = ic_cdk::call::<(String, String), (Result<()>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "record_escalation",
        (escalation_id.clone(), claim_id)
    ).await;
    Ok(escalation)
}

#[update]
async fn respond_to_escalation(
    escalation_id: String,
    responder_id: String,
    response_content: String,
    response_type: ResponseType,
) -> Result<EscalationResponse> {
    // Validate escalation exists and is open
    let escalation = match ESCALATIONS.with(|escalations| escalations.borrow().get(&escalation_id)) {
        Some(escalation) => escalation,
        None => return Err(ApiError {
            code: 404,
            message: "Escalation not found".to_string(),
        }),
    };

    if escalation.status != EscalationStatus::Open {
        return Err(ApiError {
            code: 400,
            message: "Escalation is not open for responses".to_string(),
        });
    }

    let response = EscalationResponse {
        escalation_id: escalation_id.clone(),
        responder_id,
        response_type,
        content: response_content,
        created_at: time(),
    };

    // Add response to escalation
    ESCALATION_RESPONSES.with(|responses| {
        let mut escalation_responses = responses.borrow().get(&escalation_id).unwrap_or_default();
        escalation_responses.push(response.clone());
        responses.borrow_mut().insert(escalation_id.clone(), escalation_responses);
    });

    // Update escalation status to under review
    let _ = update_escalation_status(
        escalation_id,
        EscalationStatus::UnderReview,
        None
    );

    Ok(response)
}

#[update]
fn update_escalation_status(
    escalation_id: String,
    status: EscalationStatus,
    resolution: Option<String>,
) -> Result<Escalation> {
    let mut escalation = match ESCALATIONS.with(|escalations| escalations.borrow().get(&escalation_id)) {
        Some(escalation) => escalation,
        None => return Err(ApiError {
            code: 404,
            message: "Escalation not found".to_string(),
        }),
    };

    // Validate status transition
    if !is_valid_escalation_status_transition(&escalation.status, &status) {
        return Err(ApiError {
            code: 400,
            message: "Invalid escalation status transition".to_string(),
        });
    }

    escalation.status = status.clone();
    escalation.resolution = resolution;
    
    if matches!(status, EscalationStatus::Resolved | EscalationStatus::Dismissed) {
        escalation.resolved_at = Some(time());
    }

    ESCALATIONS.with(|escalations| {
        escalations.borrow_mut().insert(escalation_id, escalation.clone());
    });

    Ok(escalation)
}

async fn initialize_escalation_stages(
    escalation_id: &str,
    reason: &EscalationReason,
) -> Result<()> {
    let mut stages = Vec::new();
    let current_time = time();
    
    // Determine escalation path based on reason
    let stage_sequence = match reason {
        EscalationReason::DisagreeWithVerdict => {
            vec![StageType::PeerReview, StageType::ExpertReview]
        }
        EscalationReason::BiasedAnalysis => {
            vec![StageType::ExpertReview, StageType::AdminReview]
        }
        EscalationReason::InappropriateContent => {
            vec![StageType::AdminReview]
        }
        EscalationReason::InsufficientEvidence => {
            vec![StageType::PeerReview, StageType::ExpertReview]
        }
        EscalationReason::TechnicalIssue => {
            vec![StageType::AdminReview]
        }
        EscalationReason::Other => {
            vec![StageType::InitialReview, StageType::ExpertReview]
        }
    };
    
    // Create stages with appropriate deadlines
    for (index, stage_type) in stage_sequence.iter().enumerate() {
        let deadline = current_time + match stage_type {
            StageType::PeerReview => PEER_REVIEW_DEADLINE,
            StageType::ExpertReview => EXPERT_REVIEW_DEADLINE,
            StageType::AdminReview => ADMIN_REVIEW_DEADLINE,
            _ => PEER_REVIEW_DEADLINE,
        };
        
        let stage = EscalationStage {
            stage_id: format!("{}_{}", escalation_id, index),
            escalation_id: escalation_id.to_string(),
            stage_type: stage_type.clone(),
            assigned_to: None,
            started_at: if index == 0 { current_time } else { 0 },
            deadline,
            completed_at: None,
            status: if index == 0 { StageStatus::Active } else { StageStatus::Pending },
            notes: None,
        };
        
        stages.push(stage);
        
        // Create timer for active stage
        if index == 0 {
            let timer = EscalationTimer {
                escalation_id: escalation_id.to_string(),
                stage_id: stage.stage_id.clone(),
                deadline,
                warning_sent: false,
                overdue_actions_taken: false,
            };
            
            ESCALATION_TIMERS.with(|timers| {
                timers.borrow_mut().insert(escalation_id.to_string(), vec![timer]);
            });
        }
    }
    
    ESCALATION_STAGES.with(|stages_map| {
        stages_map.borrow_mut().insert(escalation_id.to_string(), stages);
    });
    
    // Auto-assign first stage
    let _ = auto_assign_current_stage(escalation_id).await;
    
    Ok(())
}

async fn auto_assign_current_stage(escalation_id: &str) -> Result<()> {
    let stages = ESCALATION_STAGES.with(|stages_map| {
        stages_map.borrow().get(escalation_id).unwrap_or_default()
    });
    
    let active_stage = stages.iter().find(|s| s.status == StageStatus::Active);
    
    if let Some(stage) = active_stage {
        let assignment_tier = match stage.stage_type {
            StageType::PeerReview => AssignmentTier::MiniEscalation,
            StageType::ExpertReview => AssignmentTier::Escalation,
            StageType::AdminReview => AssignmentTier::Escalation,
            _ => AssignmentTier::MiniEscalation,
        };
        
        // Get claim category for assignment
        let escalation = ESCALATIONS.with(|escalations| {
            escalations.borrow().get(escalation_id)
        });
        
        if let Some(esc) = escalation {
            let claim_category = get_claim_category(&esc.claim_id).await?;
            
            // Request assignment from aletheian canister
            let assigned_to = ic_cdk::call::<(String, shared::ClaimCategory, AssignmentTier, Option<String>), (Result<String>,)>(
                ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
                "request_assignment",
                (esc.claim_id.clone(), claim_category, assignment_tier, None)
            ).await.map_err(|_| ApiError {
                code: 500,
                message: "Failed to request assignment".to_string(),
            })?.0?;
            
            // Update stage with assignment
            update_stage_assignment(escalation_id, &stage.stage_id, &assigned_to)?;
        }
    }
    
    Ok(())
}

#[update]
fn advance_escalation_stage(
    escalation_id: String,
    stage_completion_notes: Option<String>,
) -> Result<EscalationStage> {
    let mut stages = ESCALATION_STAGES.with(|stages_map| {
        stages_map.borrow().get(&escalation_id).unwrap_or_default()
    });
    
    // Find current active stage
    let active_stage_index = stages.iter().position(|s| s.status == StageStatus::Active);
    
    if let Some(current_index) = active_stage_index {
        // Complete current stage
        stages[current_index].status = StageStatus::Completed;
        stages[current_index].completed_at = Some(time());
        stages[current_index].notes = stage_completion_notes;
        
        // Activate next stage if exists
        if current_index + 1 < stages.len() {
            stages[current_index + 1].status = StageStatus::Active;
            stages[current_index + 1].started_at = time();
            
            // Create timer for new active stage
            let new_timer = EscalationTimer {
                escalation_id: escalation_id.clone(),
                stage_id: stages[current_index + 1].stage_id.clone(),
                deadline: stages[current_index + 1].deadline,
                warning_sent: false,
                overdue_actions_taken: false,
            };
            
            ESCALATION_TIMERS.with(|timers| {
                let mut escalation_timers = timers.borrow().get(&escalation_id).unwrap_or_default();
                escalation_timers.push(new_timer);
                timers.borrow_mut().insert(escalation_id.clone(), escalation_timers);
            });
            
            // Auto-assign new stage
            let _ = auto_assign_current_stage(&escalation_id);
        } else {
            // All stages completed - resolve escalation
            let _ = update_escalation_status(
                escalation_id.clone(),
                EscalationStatus::Resolved,
                Some("All escalation stages completed".to_string())
            );
        }
        
        ESCALATION_STAGES.with(|stages_map| {
            stages_map.borrow_mut().insert(escalation_id, stages.clone());
        });
        
        Ok(stages[current_index].clone())
    } else {
        Err(ApiError {
            code: 400,
            message: "No active stage found".to_string(),
        })
    }
}

#[update]
fn update_stage_assignment(
    escalation_id: &str,
    stage_id: &str,
    assigned_to: &str,
) -> Result<()> {
    let mut stages = ESCALATION_STAGES.with(|stages_map| {
        stages_map.borrow().get(escalation_id).unwrap_or_default()
    });
    
    if let Some(stage) = stages.iter_mut().find(|s| s.stage_id == stage_id) {
        stage.assigned_to = Some(assigned_to.to_string());
        
        ESCALATION_STAGES.with(|stages_map| {
            stages_map.borrow_mut().insert(escalation_id.to_string(), stages);
        });
    }
    
    Ok(())
}

// Timer Management

#[update]
async fn check_escalation_timers() -> u32 {
    let mut actions_taken = 0;
    let current_time = time();
    
    let all_timers: Vec<(String, Vec<EscalationTimer>)> = ESCALATION_TIMERS.with(|timers| {
        timers.borrow().iter().collect()
    });
    
    for (escalation_id, timers) in all_timers {
        for timer in timers {
            if timer.deadline < current_time && !timer.overdue_actions_taken {
                // Handle overdue stage
                let _ = handle_overdue_stage(&escalation_id, &timer.stage_id).await;
                actions_taken += 1;
                
                // Update timer
                update_timer_overdue_status(&escalation_id, &timer.stage_id);
            } else if timer.deadline - current_time <= STAGE_WARNING_TIME && !timer.warning_sent {
                // Send warning
                let _ = send_deadline_warning(&escalation_id, &timer.stage_id).await;
                
                // Update timer
                update_timer_warning_status(&escalation_id, &timer.stage_id);
            }
        }
    }
    
    actions_taken
}

async fn handle_overdue_stage(escalation_id: &str, stage_id: &str) -> Result<()> {
    let mut stages = ESCALATION_STAGES.with(|stages_map| {
        stages_map.borrow().get(escalation_id).unwrap_or_default()
    });
    
    if let Some(stage) = stages.iter_mut().find(|s| s.stage_id == stage_id) {
        stage.status = StageStatus::Overdue;
        
        // Determine action based on stage type
        match stage.stage_type {
            StageType::PeerReview | StageType::ExpertReview => {
                // Escalate to next stage or admin
                let _ = advance_escalation_stage(
                    escalation_id.to_string(),
                    Some("Previous stage overdue - auto-escalated".to_string())
                );
            }
            StageType::AdminReview => {
                // Auto-dismiss if admin review is overdue
                let _ = update_escalation_status(
                    escalation_id.to_string(),
                    EscalationStatus::Dismissed,
                    Some("Auto-dismissed due to admin review timeout".to_string())
                );
            }
            _ => {}
        }
        
        ESCALATION_STAGES.with(|stages_map| {
            stages_map.borrow_mut().insert(escalation_id.to_string(), stages);
        });
    }
    
    Ok(())
}

async fn send_deadline_warning(escalation_id: &str, stage_id: &str) -> Result<()> {
    // In a real implementation, this would send notifications
    ic_cdk::println!("Deadline warning for escalation {} stage {}", escalation_id, stage_id);
    Ok(())
}

fn update_timer_warning_status(escalation_id: &str, stage_id: &str) {
    ESCALATION_TIMERS.with(|timers| {
        if let Some(mut escalation_timers) = timers.borrow().get(escalation_id) {
            if let Some(timer) = escalation_timers.iter_mut().find(|t| t.stage_id == stage_id) {
                timer.warning_sent = true;
            }
            timers.borrow_mut().insert(escalation_id.to_string(), escalation_timers);
        }
    });
}

fn update_timer_overdue_status(escalation_id: &str, stage_id: &str) {
    ESCALATION_TIMERS.with(|timers| {
        if let Some(mut escalation_timers) = timers.borrow().get(escalation_id) {
            if let Some(timer) = escalation_timers.iter_mut().find(|t| t.stage_id == stage_id) {
                timer.overdue_actions_taken = true;
            }
            timers.borrow_mut().insert(escalation_id.to_string(), escalation_timers);
        }
    });
}

// Integration with claim and fact_ledger

#[update]
async fn handle_claim_escalation(claim_id: String, escalation_reason: String) -> Result<()> {
    // Update claim status
    let _ = ic_cdk::call::<(String, shared::ClaimStatus), (Result<shared::Claim>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "update_claim_status",
        (claim_id.clone(), shared::ClaimStatus::Escalated)
    ).await;
    
    // Record in fact ledger
    let _ = ic_cdk::call::<(String, String), (Result<()>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "record_escalation_event",
        (claim_id, escalation_reason)
    ).await;
    
    Ok(())
}

#[query]
fn get_escalation_stages(escalation_id: String) -> Vec<EscalationStage> {
    ESCALATION_STAGES.with(|stages_map| {
        stages_map.borrow().get(&escalation_id).unwrap_or_default()
    })
}

#[query]
fn get_overdue_stages() -> Vec<EscalationStage> {
    let current_time = time();
    let mut overdue_stages = Vec::new();
    
    ESCALATION_STAGES.with(|stages_map| {
        for (_, stages) in stages_map.borrow().iter() {
            for stage in stages {
                if stage.deadline < current_time && 
                   matches!(stage.status, StageStatus::Active | StageStatus::Pending) {
                    overdue_stages.push(stage);
                }
            }
        }
    });
    
    overdue_stages
}

#[query]
fn get_escalation(escalation_id: String) -> Result<Escalation> {
    match ESCALATIONS.with(|escalations| escalations.borrow().get(&escalation_id)) {
        Some(escalation) => Ok(escalation),
        None => Err(ApiError {
            code: 404,
            message: "Escalation not found".to_string(),
        }),
    }
}

#[query]
fn get_escalation_responses(escalation_id: String) -> Vec<EscalationResponse> {
    ESCALATION_RESPONSES.with(|responses| {
        responses.borrow().get(&escalation_id).unwrap_or_default()
    })
}

#[query]
fn get_claim_escalations(claim_id: String) -> Vec<Escalation> {
    ESCALATIONS.with(|escalations| {
        escalations
            .borrow()
            .iter()
            .filter(|(_, escalation)| escalation.claim_id == claim_id)
            .map(|(_, escalation)| escalation)
            .collect()
    })
}

#[query]
fn get_user_escalations(user_id: String) -> Vec<Escalation> {
    ESCALATIONS.with(|escalations| {
        escalations
            .borrow()
            .iter()
            .filter(|(_, escalation)| escalation.escalated_by == user_id)
            .map(|(_, escalation)| escalation)
            .collect()
    })
}

#[query]
fn get_open_escalations() -> Vec<Escalation> {
    ESCALATIONS.with(|escalations| {
        escalations
            .borrow()
            .iter()
            .filter(|(_, escalation)| escalation.status == EscalationStatus::Open)
            .map(|(_, escalation)| escalation)
            .collect()
    })
}

#[query]
fn get_escalations_under_review() -> Vec<Escalation> {
    ESCALATIONS.with(|escalations| {
        escalations
            .borrow()
            .iter()
            .filter(|(_, escalation)| escalation.status == EscalationStatus::UnderReview)
            .map(|(_, escalation)| escalation)
            .collect()
    })
}

#[query]
fn get_escalations_by_reason(reason: EscalationReason) -> Vec<Escalation> {
    ESCALATIONS.with(|escalations| {
        escalations
            .borrow()
            .iter()
            .filter(|(_, escalation)| escalation.reason == reason)
            .map(|(_, escalation)| escalation)
            .collect()
    })
}

#[query]
fn get_escalation_metrics() -> EscalationMetrics {
    let all_escalations: Vec<Escalation> = ESCALATIONS.with(|escalations| {
        escalations
            .borrow()
            .iter()
            .map(|(_, escalation)| escalation)
            .collect()
    });

    let total_escalations = all_escalations.len() as u32;
    let resolved_escalations = all_escalations
        .iter()
        .filter(|e| e.status == EscalationStatus::Resolved)
        .count() as u32;
    let dismissed_escalations = all_escalations
        .iter()
        .filter(|e| e.status == EscalationStatus::Dismissed)
        .count() as u32;

    let overdue_escalations = get_overdue_stages().len() as u32;
    
    let auto_resolved_escalations = all_escalations
        .iter()
        .filter(|e| e.resolution.as_ref().map_or(false, |r| r.contains("auto")))
        .count() as u32;

    // Calculate average resolution time
    let resolved_times: Vec<u64> = all_escalations
        .iter()
        .filter_map(|e| {
            if let Some(resolved_at) = e.resolved_at {
                Some(resolved_at - e.created_at)
            } else {
                None
            }
        })
        .collect();

    let average_resolution_time = if !resolved_times.is_empty() {
        resolved_times.iter().sum::<u64>() / resolved_times.len() as u64
    } else {
        0
    };

    // Calculate escalation rate (would need total claims from claim canister)
    let escalation_rate = 0.05; // Placeholder - 5%

    EscalationMetrics {
        total_escalations,
        resolved_escalations,
        dismissed_escalations,
        average_resolution_time,
        escalation_rate,
        overdue_escalations,
        auto_resolved_escalations,
    }
}

async fn get_claim_category(claim_id: &str) -> Result<shared::ClaimCategory> {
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

#[update]
async fn auto_dismiss_stale_escalations() -> u32 {
    let current_time = time();
    let cutoff_time = current_time - ESCALATION_AUTO_DISMISS_TIME;
    let mut dismissed_count = 0;

    let stale_escalations: Vec<String> = ESCALATIONS.with(|escalations| {
        escalations
            .borrow()
            .iter()
            .filter(|(_, escalation)| {
                escalation.status == EscalationStatus::Open &&
                escalation.created_at < cutoff_time
            })
            .map(|(id, _)| id)
            .collect()
    });

    for escalation_id in stale_escalations {
        let _ = update_escalation_status(
            escalation_id,
            EscalationStatus::Dismissed,
            Some("Auto-dismissed due to inactivity".to_string())
        );
        dismissed_count += 1;
    }

    dismissed_count
}

// Helper functions

async fn auto_assign_escalation(escalation_id: &str, reason: &EscalationReason) -> Result<()> {
    // Determine assignment strategy based on escalation reason
    let assignment_tier = match reason {
        EscalationReason::DisagreeWithVerdict => "peer_review",
        EscalationReason::BiasedAnalysis => "senior_review",
        EscalationReason::InappropriateContent => "moderation",
    // Advance to next stage
    let _ = advance_escalation_stage(escalation_id, Some("Response received".to_string()));
    let qualified_reviewers = get_qualified_escalation_reviewers(assignment_tier).await?;
    
    if !qualified_reviewers.is_empty() {
        let selected_reviewer = select_best_reviewer(&qualified_reviewers);
        
        ESCALATION_ASSIGNMENTS.with(|assignments| {
            assignments.borrow_mut().insert(escalation_id.to_string(), selected_reviewer);
        });
    }

    Ok(())
}

async fn get_qualified_escalation_reviewers(tier: &str) -> Result<Vec<String>> {
    match tier {
        "peer_review" => {
            // Get Journeyman+ aletheians
            let aletheians = ic_cdk::call::<(), (Vec<shared::AletheianProfile>,)>(
                ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
                "get_approved_aletheians",
                ()
            ).await.map_err(|_| ApiError {
                code: 500,
                message: "Failed to get aletheians".to_string(),
            })?.0;

            Ok(aletheians
                .into_iter()
                .filter(|a| matches!(a.rank, shared::AletheianRank::Journeyman | shared::AletheianRank::Expert | shared::AletheianRank::Master))
                .map(|a| a.user_id)
                .collect())
        },
        "senior_review" | "expert_review" => {
            // Get Expert+ aletheians
            let aletheians = ic_cdk::call::<(), (Vec<shared::AletheianProfile>,)>(
                ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
                "get_approved_aletheians",
                ()
            ).await.map_err(|_| ApiError {
                code: 500,
                message: "Failed to get aletheians".to_string(),
            })?.0;

            Ok(aletheians
                .into_iter()
                .filter(|a| matches!(a.rank, shared::AletheianRank::Expert | shared::AletheianRank::Master))
                .map(|a| a.user_id)
                .collect())
        },
        "moderation" | "technical_support" | "general_review" => {
            // Get admins
            let admins = ic_cdk::call::<(), (Vec<User>,)>(
                ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
                "get_all_admins",
                ()
            ).await.map_err(|_| ApiError {
                code: 500,
                message: "Failed to get admins".to_string(),
            })?.0;

            Ok(admins.into_iter().map(|a| a.id).collect())
        },
        _ => Ok(vec![]),
    }
}

fn select_best_reviewer(reviewers: &[String]) -> String {
    // Simple selection - in production, consider workload and expertise
    reviewers.first().unwrap_or(&"".to_string()).clone()
}

fn is_valid_escalation_status_transition(from: &EscalationStatus, to: &EscalationStatus) -> bool {
    match (from, to) {
        (EscalationStatus::Open, EscalationStatus::UnderReview) => true,
        (EscalationStatus::UnderReview, EscalationStatus::Resolved) => true,
        (EscalationStatus::UnderReview, EscalationStatus::Dismissed) => true,
        (EscalationStatus::Open, EscalationStatus::Dismissed) => true,
        _ => false,
    }
}

fn generate_escalation_id(claim_id: &str) -> String {
    format!("escalation_{}_{}", claim_id, time())
}
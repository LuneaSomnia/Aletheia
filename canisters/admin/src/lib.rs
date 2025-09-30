use ic_cdk::api::time;
use ic_cdk_macros::{init, post_upgrade, pre_upgrade, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    DefaultMemoryImpl, StableBTreeMap,
};
use shared::{ApiError, Result, User, UserRole, Escalation, EscalationStatus, Claim, ClaimStatus, AletheianProfile};
use std::cell::RefCell;
use std::collections::HashMap;

type Memory = VirtualMemory<DefaultMemoryImpl>;

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct AdminAction {
    pub id: String,
    pub admin_id: String,
    pub action_type: AdminActionType,
    pub target_id: String,
    pub reason: String,
    pub created_at: u64,
    pub metadata: Option<String>,
    pub requires_approval: bool,
    pub approved_by: Option<String>,
    pub approved_at: Option<u64>,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
enum AdminActionType {
    SuspendUser,
    ReactivateUser,
    ApproveAletheian,
    RejectAletheian,
    FlagContent,
    UnflagContent,
    UpdateUserRole,
    DeleteContent,
    ResolveEscalation,
    DismissEscalation,
    OverrideVerdict,
    BanUser,
    UnbanUser,
    ModerateContent,
    CreatePolicy,
    UpdatePolicy,
    GrantPermission,
    RevokePermission,
    SystemMaintenance,
    EmergencyAction,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct PlatformStats {
    pub total_users: u32,
    pub total_aletheians: u32,
    pub total_claims: u32,
    pub total_verdicts: u32,
    pub pending_escalations: u32,
    pub flagged_content: u32,
    pub active_sessions: u32,
    pub platform_health_score: f64,
    pub average_resolution_time: u64,
    pub escalation_rate: f64,
    pub aletheian_approval_rate: f64,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct GovernanceProposal {
    pub id: String,
    pub proposer_id: String,
    pub title: String,
    pub description: String,
    pub proposal_type: ProposalType,
    pub status: ProposalStatus,
    pub votes_for: u32,
    pub votes_against: u32,
    pub created_at: u64,
    pub voting_deadline: u64,
    pub execution_payload: Option<String>,
    pub executed_at: Option<u64>,
    pub impact_assessment: Option<String>,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
enum ProposalType {
    PolicyChange,
    ParameterUpdate,
    AletheianStandards,
    PlatformUpgrade,
    EmergencyAction,
    BudgetAllocation,
    FeatureToggle,
    SecurityUpdate,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
enum ProposalStatus {
    Active,
    Passed,
    Rejected,
    Executed,
    Expired,
    Cancelled,
    UnderReview,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct EscalationWorkflow {
    escalation_id: String,
    current_stage: EscalationStage,
    assigned_admin: Option<String>,
    priority: EscalationPriority,
    sla_deadline: u64,
    workflow_history: Vec<WorkflowStep>,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
enum EscalationStage {
    Initial,
    Investigation,
    Review,
    Resolution,
    Closed,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
enum EscalationPriority {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct WorkflowStep {
    stage: EscalationStage,
    admin_id: String,
    action: String,
    timestamp: u64,
    notes: Option<String>,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct AdminPermission {
    permission_id: String,
    name: String,
    description: String,
    scope: PermissionScope,
    granted_at: u64,
    granted_by: String,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
enum PermissionScope {
    Global,
    Category(String),
    User(String),
    Temporary(u64), // Expires at timestamp
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static ADMIN_ACTIONS: RefCell<StableBTreeMap<String, AdminAction, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))),
        )
    );

    static ADMINS: RefCell<StableBTreeMap<String, User, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(1))),
        )
    );

    static GOVERNANCE_PROPOSALS: RefCell<StableBTreeMap<String, GovernanceProposal, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(2))),
        )
    );

    static ADMIN_PERMISSIONS: RefCell<StableBTreeMap<String, Vec<AdminPermission>, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(3))),
        )
    );

    static ESCALATION_WORKFLOWS: RefCell<StableBTreeMap<String, EscalationWorkflow, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(4))),
        )
    );

    static PLATFORM_POLICIES: RefCell<StableBTreeMap<String, String, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(5))),
        )
    );

    static OWNER: RefCell<Option<ic_cdk::export::Principal>> = RefCell::new(None);
}

#[init]
fn init() {
    ic_cdk::println!("Admin canister initialized with comprehensive governance and escalation management");
    
    let caller = ic_cdk::caller();
    OWNER.with(|owner| {
        *owner.borrow_mut() = Some(caller);
    });
    
    // Create default admin user with full permissions
    let admin_user = User {
        id: caller.to_text(),
        email: "admin@aletheia.com".to_string(),
        role: UserRole::Admin,
        created_at: time(),
        is_active: true,
    };

    ADMINS.with(|admins| {
        admins.borrow_mut().insert(caller.to_text(), admin_user);
    });

    // Grant comprehensive permissions to owner
    let owner_permissions = vec![
        AdminPermission {
            permission_id: "manage_users".to_string(),
            name: "User Management".to_string(),
            description: "Full user account management".to_string(),
            scope: PermissionScope::Global,
            granted_at: time(),
            granted_by: caller.to_text(),
        },
        AdminPermission {
            permission_id: "manage_aletheians".to_string(),
            name: "Aletheian Management".to_string(),
            description: "Approve and manage Aletheians".to_string(),
            scope: PermissionScope::Global,
            granted_at: time(),
            granted_by: caller.to_text(),
        },
        AdminPermission {
            permission_id: "manage_escalations".to_string(),
            name: "Escalation Management".to_string(),
            description: "Handle escalations and disputes".to_string(),
            scope: PermissionScope::Global,
            granted_at: time(),
            granted_by: caller.to_text(),
        },
        AdminPermission {
            permission_id: "manage_content".to_string(),
            name: "Content Moderation".to_string(),
            description: "Moderate and flag content".to_string(),
            scope: PermissionScope::Global,
            granted_at: time(),
            granted_by: caller.to_text(),
        },
        AdminPermission {
            permission_id: "view_analytics".to_string(),
            name: "Analytics Access".to_string(),
            description: "View platform analytics and reports".to_string(),
            scope: PermissionScope::Global,
            granted_at: time(),
            granted_by: caller.to_text(),
        },
        AdminPermission {
            permission_id: "manage_governance".to_string(),
            name: "Governance Management".to_string(),
            description: "Create and manage governance proposals".to_string(),
            scope: PermissionScope::Global,
            granted_at: time(),
            granted_by: caller.to_text(),
        },
        AdminPermission {
            permission_id: "system_admin".to_string(),
            name: "System Administration".to_string(),
            description: "Full system administration access".to_string(),
            scope: PermissionScope::Global,
            granted_at: time(),
            granted_by: caller.to_text(),
        },
    ];
    
    ADMIN_PERMISSIONS.with(|permissions| {
        permissions.borrow_mut().insert(caller.to_text(), owner_permissions);
    });
    
    // Initialize default platform policies
    let default_policies = vec![
        ("escalation_sla_hours".to_string(), "48".to_string()),
        ("max_aletheian_workload".to_string(), "5".to_string()),
        ("min_confidence_threshold".to_string(), "0.7".to_string()),
        ("auto_escalation_rate".to_string(), "0.1".to_string()),
    ];
    
    PLATFORM_POLICIES.with(|policies| {
        for (key, value) in default_policies {
            policies.borrow_mut().insert(key, value);
        }
    });
}

#[pre_upgrade]
fn pre_upgrade() {
    ic_cdk::println!("Admin canister pre-upgrade");
}

#[post_upgrade]
fn post_upgrade() {
    ic_cdk::println!("Admin canister post-upgrade");
}

#[update]
async fn handle_escalation_comprehensive(
    escalation_id: String,
    action: EscalationAction,
    admin_id: String,
    reason: String,
    priority: Option<EscalationPriority>,
) -> Result<EscalationWorkflow> {
    let caller = ic_cdk::caller();
    let caller_id = caller.to_text();
    
    // Verify caller has escalation management permissions
    if !has_permission(&caller_id, "manage_escalations") {
        return Err(ApiError {
            code: 403,
            message: "Insufficient permissions for escalation management".to_string(),
        });
    }

    // Get or create escalation workflow
    let mut workflow = ESCALATION_WORKFLOWS.with(|workflows| {
        workflows.borrow().get(&escalation_id).unwrap_or_else(|| {
            let sla_hours = PLATFORM_POLICIES.with(|policies| {
                policies.borrow().get("escalation_sla_hours")
                    .and_then(|h| h.parse::<u64>().ok())
                    .unwrap_or(48)
            });
            
            EscalationWorkflow {
                escalation_id: escalation_id.clone(),
                current_stage: EscalationStage::Initial,
                assigned_admin: Some(admin_id.clone()),
                priority: priority.unwrap_or(EscalationPriority::Medium),
                sla_deadline: time() + (sla_hours * 60 * 60 * 1_000_000_000),
                workflow_history: Vec::new(),
            }
        })
    });

    // Update workflow based on action
    let new_stage = match action {
        EscalationAction::Resolve => EscalationStage::Resolution,
        EscalationAction::Dismiss => EscalationStage::Closed,
        EscalationAction::Escalate => EscalationStage::Review,
    };
    
    let workflow_step = WorkflowStep {
        stage: new_stage.clone(),
        admin_id: caller_id.clone(),
        action: format!("{:?}", action),
        timestamp: time(),
        notes: Some(reason.clone()),
    };
    
    workflow.current_stage = new_stage;
    workflow.workflow_history.push(workflow_step);
    
    // Store updated workflow
    ESCALATION_WORKFLOWS.with(|workflows| {
        workflows.borrow_mut().insert(escalation_id.clone(), workflow.clone());
    });

    // Execute the escalation action
    match action {
        EscalationAction::Resolve => {
            let _ = ic_cdk::call::<(String, EscalationStatus, Option<String>), (Result<Escalation>,)>(
                ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
                "update_escalation_status",
                (escalation_id.clone(), EscalationStatus::Resolved, Some(reason.clone()))
            ).await;
        },
        EscalationAction::Dismiss => {
            let _ = ic_cdk::call::<(String, EscalationStatus, Option<String>), (Result<Escalation>,)>(
                ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
                "update_escalation_status",
                (escalation_id.clone(), EscalationStatus::Dismissed, Some(reason.clone()))
            ).await;
        },
        EscalationAction::Escalate => {
            // Trigger higher-tier escalation
            let _ = ic_cdk::call::<(String, String), (Result<()>,)>(
                ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
                "escalate_to_senior_review",
                (escalation_id.clone(), reason.clone())
            ).await;
        },
    }

    // Record admin action
    let admin_action = create_admin_action_internal(
        caller_id,
        AdminActionType::ResolveEscalation,
        escalation_id,
        reason,
        Some(format!("Escalation workflow action: {:?}", action)),
        false, // No approval needed for escalation actions
    )?;

    Ok(workflow)
}

#[update]
async fn bulk_escalation_management(
    escalation_ids: Vec<String>,
    action: EscalationAction,
    admin_id: String,
    reason: String,
) -> Result<Vec<EscalationWorkflow>> {
    let caller = ic_cdk::caller();
    let caller_id = caller.to_text();
    
    if !has_permission(&caller_id, "manage_escalations") {
        return Err(ApiError {
            code: 403,
            message: "Insufficient permissions for bulk escalation management".to_string(),
        });
    }
    
    let mut results = Vec::new();
    
    for escalation_id in escalation_ids {
        match handle_escalation_comprehensive(
            escalation_id,
            action.clone(),
            admin_id.clone(),
            reason.clone(),
            None,
        ).await {
            Ok(workflow) => results.push(workflow),
            Err(_) => continue, // Skip failed escalations but continue processing
        }
    }
    
    Ok(results)
}

#[update]
fn create_platform_policy(
    policy_key: String,
    policy_value: String,
    admin_id: String,
) -> Result<AdminAction> {
    let caller = ic_cdk::caller();
    let caller_id = caller.to_text();
    
    if !has_permission(&caller_id, "system_admin") {
        return Err(ApiError {
            code: 403,
            message: "Insufficient permissions for policy management".to_string(),
        });
    }
    
    PLATFORM_POLICIES.with(|policies| {
        policies.borrow_mut().insert(policy_key.clone(), policy_value.clone());
    });
    
    let admin_action = create_admin_action_internal(
        caller_id,
        AdminActionType::CreatePolicy,
        policy_key.clone(),
        format!("Created policy: {} = {}", policy_key, policy_value),
        Some(format!("Policy creation: {}", policy_key)),
        true, // Requires approval for policy changes
    )?;
    
    Ok(admin_action)
}

#[query]
fn get_platform_policies() -> HashMap<String, String> {
    PLATFORM_POLICIES.with(|policies| {
        policies.borrow().iter().collect()
    })
}

#[update]
fn approve_admin_action(action_id: String, approver_id: String) -> Result<AdminAction> {
    let caller = ic_cdk::caller();
    let caller_id = caller.to_text();
    
    if !has_permission(&caller_id, "system_admin") {
        return Err(ApiError {
            code: 403,
            message: "Insufficient permissions to approve actions".to_string(),
        });
    }
    
    let mut action = match ADMIN_ACTIONS.with(|actions| actions.borrow().get(&action_id)) {
        Some(action) => action,
        None => return Err(ApiError {
            code: 404,
            message: "Admin action not found".to_string(),
        }),
    };
    
    if !action.requires_approval {
        return Err(ApiError {
            code: 400,
            message: "Action does not require approval".to_string(),
        });
    }
    
    if action.approved_by.is_some() {
        return Err(ApiError {
            code: 409,
            message: "Action already approved".to_string(),
        });
    }
    
    action.approved_by = Some(approver_id);
    action.approved_at = Some(time());
    
    ADMIN_ACTIONS.with(|actions| {
        actions.borrow_mut().insert(action_id, action.clone());
    });
    
    Ok(action)
}

#[update]
async fn handle_escalation_governance(
    escalation_id: String,
    action: EscalationAction,
    admin_id: String,
    reason: String,
) -> Result<AdminAction> {
    let caller = ic_cdk::caller();
    let caller_id = caller.to_text();
    
    // Verify caller is admin with escalation permissions
    if !has_permission(&caller_id, "manage_escalations") {
        return Err(ApiError {
            code: 403,
            message: "Insufficient permissions for escalation management".to_string(),
        });
    }

    // Get escalation details
    let escalation = ic_cdk::call::<(String,), (Result<Escalation>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "get_escalation",
        (escalation_id.clone(),)
    ).await.map_err(|_| ApiError {
        code: 500,
        message: "Failed to get escalation".to_string(),
    })?.0?;

    let action_type = match action {
        EscalationAction::Resolve => AdminActionType::ResolveEscalation,
        EscalationAction::Dismiss => AdminActionType::DismissEscalation,
        EscalationAction::Escalate => AdminActionType::OverrideVerdict,
    };

    // Execute the action
    match action {
        EscalationAction::Resolve => {
            let _ = ic_cdk::call::<(String, EscalationStatus, Option<String>), (Result<Escalation>,)>(
                ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
                "update_escalation_status",
                (escalation_id.clone(), EscalationStatus::Resolved, Some(reason.clone()))
            ).await;
        },
        EscalationAction::Dismiss => {
            let _ = ic_cdk::call::<(String, EscalationStatus, Option<String>), (Result<Escalation>,)>(
                ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
                "update_escalation_status",
                (escalation_id.clone(), EscalationStatus::Dismissed, Some(reason.clone()))
            ).await;
        },
        EscalationAction::Escalate => {
            // Trigger tier 3 assignment for the claim
            let _ = ic_cdk::call::<(String, String), (Result<()>,)>(
                ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
                "escalate_claim",
                (escalation.claim_id.clone(), reason.clone())
            ).await;
        },
    }

    // Record admin action
    let admin_action = create_admin_action_internal(
        caller_id,
        action_type,
        escalation_id,
        reason,
        Some(format!("Escalation governance action: {:?}", action)),
        false,
    )?;

    Ok(admin_action)
}

#[update]
async fn manage_aletheian_approval(
    aletheian_id: String,
    approved: bool,
    admin_id: String,
    reason: String,
) -> Result<AdminAction> {
    let caller = ic_cdk::caller();
    let caller_id = caller.to_text();
    
    if !has_permission(&caller_id, "manage_aletheians") {
        return Err(ApiError {
            code: 403,
            message: "Insufficient permissions for aletheian management".to_string(),
        });
    }

    // Update aletheian approval status
    let _ = ic_cdk::call::<(String, bool), (Result<shared::AletheianProfile>,)>(
        ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
        "approve_aletheian",
        (aletheian_id.clone(), approved)
    ).await.map_err(|_| ApiError {
        code: 500,
        message: "Failed to update aletheian status".to_string(),
    })?;

    let action_type = if approved {
        AdminActionType::ApproveAletheian
    } else {
        AdminActionType::RejectAletheian
    };

    let admin_action = create_admin_action_internal(
        caller_id,
        action_type,
        aletheian_id,
        reason,
        None,
        false,
    )?;

    Ok(admin_action)
}

#[update]
fn create_governance_proposal(
    title: String,
    description: String,
    proposal_type: ProposalType,
    voting_duration_hours: u32,
) -> Result<GovernanceProposal> {
    let caller = ic_cdk::caller();
    let caller_id = caller.to_text();
    
    if !has_permission(&caller_id, "manage_governance") {
        return Err(ApiError {
            code: 403,
            message: "Insufficient permissions for governance proposals".to_string(),
        });
    }

    let proposal_id = generate_proposal_id();
    let voting_deadline = time() + (voting_duration_hours as u64 * 60 * 60 * 1_000_000_000);
    
    let proposal = GovernanceProposal {
        id: proposal_id.clone(),
        proposer_id: caller_id,
        title,
        description,
        proposal_type,
        status: ProposalStatus::Active,
        votes_for: 0,
        votes_against: 0,
        created_at: time(),
        voting_deadline,
        execution_payload: None,
        executed_at: None,
        impact_assessment: None,
    };

    GOVERNANCE_PROPOSALS.with(|proposals| {
        proposals.borrow_mut().insert(proposal_id, proposal.clone());
    });

    Ok(proposal)
}

#[update]
fn vote_on_proposal(proposal_id: String, vote_for: bool) -> Result<GovernanceProposal> {
    let caller = ic_cdk::caller();
    let caller_id = caller.to_text();
    
    if !is_admin(&caller_id) {
        return Err(ApiError {
            code: 403,
            message: "Only admins can vote on proposals".to_string(),
        });
    }

    let mut proposal = match GOVERNANCE_PROPOSALS.with(|proposals| proposals.borrow().get(&proposal_id)) {
        Some(proposal) => proposal,
        None => return Err(ApiError {
            code: 404,
            message: "Proposal not found".to_string(),
        }),
    };

    if proposal.status != ProposalStatus::Active {
        return Err(ApiError {
            code: 400,
            message: "Proposal is not active".to_string(),
        });
    }

    if time() > proposal.voting_deadline {
        proposal.status = ProposalStatus::Expired;
        GOVERNANCE_PROPOSALS.with(|proposals| {
            proposals.borrow_mut().insert(proposal_id, proposal.clone());
        });
        return Err(ApiError {
            code: 400,
            message: "Voting period has expired".to_string(),
        });
    }

    // Record vote
    if vote_for {
        proposal.votes_for += 1;
    } else {
        proposal.votes_against += 1;
    }

    // Check if proposal should pass (simple majority for now)
    let total_votes = proposal.votes_for + proposal.votes_against;
    let admin_count = get_admin_count();
    
    if total_votes >= (admin_count / 2 + 1) {
        if proposal.votes_for > proposal.votes_against {
            proposal.status = ProposalStatus::Passed;
        } else {
            proposal.status = ProposalStatus::Rejected;
        }
    }

    GOVERNANCE_PROPOSALS.with(|proposals| {
        proposals.borrow_mut().insert(proposal_id, proposal.clone());
    });

    Ok(proposal)
}

#[update]
fn grant_admin_permission(
    admin_id: String, 
    permission_id: String,
    permission_name: String,
    scope: PermissionScope,
) -> Result<()> {
    let caller = ic_cdk::caller();
    let caller_id = caller.to_text();
    
    // Only owner can grant permissions
    let is_owner = OWNER.with(|owner| {
        owner.borrow().map_or(false, |o| o.to_text() == caller_id)
    });
    
    if !is_owner {
        return Err(ApiError {
            code: 403,
            message: "Only owner can grant permissions".to_string(),
        });
    }
    
    let permission = AdminPermission {
        permission_id: permission_id.clone(),
        name: permission_name,
        description: format!("Permission: {}", permission_id),
        scope,
        granted_at: time(),
        granted_by: caller_id,
    };

    ADMIN_PERMISSIONS.with(|permissions| {
        let mut admin_perms = permissions.borrow().get(&admin_id).unwrap_or_default();
        if !admin_perms.iter().any(|p| p.permission_id == permission_id) {
            admin_perms.push(permission);
            permissions.borrow_mut().insert(admin_id, admin_perms);
        }
    });

    Ok(())
}

#[update]
fn revoke_admin_permission(admin_id: String, permission_id: String) -> Result<()> {
    let caller = ic_cdk::caller();
    let caller_id = caller.to_text();
    
    let is_owner = OWNER.with(|owner| {
        owner.borrow().map_or(false, |o| o.to_text() == caller_id)
    });
    
    if !is_owner {
        return Err(ApiError {
            code: 403,
            message: "Only owner can revoke permissions".to_string(),
        });
    }

    ADMIN_PERMISSIONS.with(|permissions| {
        let mut admin_perms = permissions.borrow().get(&admin_id).unwrap_or_default();
        admin_perms.retain(|p| p.permission_id != permission_id);
        permissions.borrow_mut().insert(admin_id, admin_perms);
    });

    Ok(())
}

#[update]
async fn bulk_moderate_content(
    content_ids: Vec<String>,
    action: ModerationAction,
    reason: String,
) -> Result<Vec<AdminAction>> {
    let caller = ic_cdk::caller();
    let caller_id = caller.to_text();
    
    if !has_permission(&caller_id, "manage_content") {
        return Err(ApiError {
            code: 403,
            message: "Insufficient permissions for content moderation".to_string(),
        });
    }

    let mut actions = Vec::new();
    
    for content_id in content_ids {
        let action_type = match action {
            ModerationAction::Flag => AdminActionType::FlagContent,
            ModerationAction::Unflag => AdminActionType::UnflagContent,
            ModerationAction::Delete => AdminActionType::DeleteContent,
        };

        // Execute moderation action
        match action {
            ModerationAction::Flag => {
                let _ = ic_cdk::call::<(String, bool, Option<String>), (Result<Claim>,)>(
                    ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
                    "flag_claim",
                    (content_id.clone(), true, Some(reason.clone()))
                ).await;
            },
            ModerationAction::Unflag => {
                let _ = ic_cdk::call::<(String, bool, Option<String>), (Result<Claim>,)>(
                    ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
                    "flag_claim",
                    (content_id.clone(), false, Some(reason.clone()))
                ).await;
            },
            ModerationAction::Delete => {
                // Implement content deletion logic
            },
        }

        let admin_action = create_admin_action_internal(
            caller_id.clone(),
            action_type,
            content_id,
            reason.clone(),
            Some(format!("Bulk moderation: {:?}", action)),
            false,
        )?;

        actions.push(admin_action);
    }

    Ok(actions)
}

#[query]
fn get_platform_stats() -> PlatformStats {
    // Aggregate stats from all canisters
    // Mock stats for now - in production, these would be async calls to other canisters
    let user_count = 1247u32;
    let aletheian_count = 89u32;
    let total_claims = 3456u32;
    let total_verdicts = 2890u32;
    let pending_escalations = 23u32;
    let flagged_content = 12u32;
    let active_sessions = 156u32;
    
    // Calculate enhanced metrics
    let average_resolution_time = calculate_average_resolution_time();
    let escalation_rate = if total_verdicts > 0 { 
        pending_escalations as f64 / total_verdicts as f64 
    } else { 
        0.0 
    };
    let aletheian_approval_rate = calculate_aletheian_approval_rate();
    
    let health_score = calculate_enhanced_platform_health_score(
        user_count,
        aletheian_count,
        pending_escalations,
        escalation_rate,
        average_resolution_time,
    );

    PlatformStats {
        total_users: user_count,
        total_aletheians: aletheian_count,
        total_claims,
        total_verdicts,
        pending_escalations,
        flagged_content,
        active_sessions,
        platform_health_score: health_score,
        average_resolution_time,
        escalation_rate,
        aletheian_approval_rate,
    }
}

#[query]
fn get_escalation_workflows(status_filter: Option<EscalationStage>) -> Vec<EscalationWorkflow> {
    ESCALATION_WORKFLOWS.with(|workflows| {
        workflows
            .borrow()
            .iter()
            .filter(|(_, workflow)| {
                status_filter.as_ref().map_or(true, |status| &workflow.current_stage == status)
            })
            .map(|(_, workflow)| workflow)
            .collect()
    })
}

#[query]
fn get_overdue_escalations() -> Vec<EscalationWorkflow> {
    let current_time = time();
    
    ESCALATION_WORKFLOWS.with(|workflows| {
        workflows
            .borrow()
            .iter()
            .filter(|(_, workflow)| {
                workflow.sla_deadline < current_time && 
                !matches!(workflow.current_stage, EscalationStage::Closed)
            })
            .map(|(_, workflow)| workflow)
            .collect()
    })
}

#[query]
fn get_governance_proposals(status_filter: Option<ProposalStatus>) -> Vec<GovernanceProposal> {
    GOVERNANCE_PROPOSALS.with(|proposals| {
        proposals
            .borrow()
            .iter()
            .filter(|(_, proposal)| {
                status_filter.as_ref().map_or(true, |status| &proposal.status == status)
            })
            .map(|(_, proposal)| proposal)
            .collect()
    })
}

#[query]
fn get_admin_permissions(admin_id: String) -> Vec<AdminPermission> {
    ADMIN_PERMISSIONS.with(|permissions| {
        permissions.borrow().get(&admin_id).unwrap_or_default()
    })
}

// Helper functions and types

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
enum EscalationAction {
    Resolve,
    Dismiss,
    Escalate,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
enum ModerationAction {
    Flag,
    Unflag,
    Delete,
}

// Enhanced helper functions

fn calculate_average_resolution_time() -> u64 {
    let resolved_workflows: Vec<EscalationWorkflow> = ESCALATION_WORKFLOWS.with(|workflows| {
        workflows
            .borrow()
            .iter()
            .filter(|(_, workflow)| matches!(workflow.current_stage, EscalationStage::Closed))
            .map(|(_, workflow)| workflow)
            .collect()
    });
    
    if resolved_workflows.is_empty() {
        return 0;
    }
    
    let total_time: u64 = resolved_workflows
        .iter()
        .filter_map(|workflow| {
            workflow.workflow_history
                .last()
                .map(|last_step| last_step.timestamp - workflow.workflow_history[0].timestamp)
        })
        .sum();
    
    total_time / resolved_workflows.len() as u64
}

fn calculate_aletheian_approval_rate() -> f64 {
    // Mock calculation - in production, would query aletheian canister
    0.75 // 75% approval rate
}

fn calculate_enhanced_platform_health_score(
    user_count: u32,
    aletheian_count: u32,
    pending_escalations: u32,
    escalation_rate: f64,
    avg_resolution_time: u64,
) -> f64 {
    // Enhanced health score calculation
    let user_aletheian_ratio = if aletheian_count > 0 {
        user_count as f64 / aletheian_count as f64
    } else {
        0.0
    };
    
    // Ideal ratio is around 20:1 users to aletheians
    let ratio_score = if user_aletheian_ratio > 0.0 {
        1.0 - (user_aletheian_ratio - 20.0).abs() / 20.0
    } else {
        0.0
    }.max(0.0).min(1.0);
    
    // Escalation pressure (lower is better)
    let escalation_score = (1.0 - escalation_rate * 10.0).max(0.0).min(1.0);
    
    // Resolution time score (faster is better, target 24 hours)
    let target_resolution_time = 24 * 60 * 60 * 1_000_000_000; // 24 hours in nanoseconds
    let resolution_score = if avg_resolution_time > 0 {
        (target_resolution_time as f64 / avg_resolution_time as f64).min(1.0)
    } else {
        1.0
    };
    
    // Weighted average
    (ratio_score * 0.4 + escalation_score * 0.3 + resolution_score * 0.3) * 100.0
}

fn create_admin_action_internal(
    admin_id: String,
    action_type: AdminActionType,
    target_id: String,
    reason: String,
    metadata: Option<String>,
    requires_approval: bool,
) -> Result<AdminAction> {
    let action_id = generate_action_id();
    
    let admin_action = AdminAction {
        id: action_id.clone(),
        admin_id,
        action_type,
        target_id,
        reason,
        created_at: time(),
        metadata,
        requires_approval,
        approved_by: None,
        approved_at: None,
    };

    ADMIN_ACTIONS.with(|actions| {
        actions.borrow_mut().insert(action_id, admin_action.clone());
    });

    Ok(admin_action)
}

fn has_permission(admin_id: &str, permission: &str) -> bool {
    if !is_admin(admin_id) {
        return false;
    }

    ADMIN_PERMISSIONS.with(|permissions| {
        permissions
            .borrow()
            .get(admin_id)
            .map_or(false, |perms| {
                perms.iter().any(|p| {
                    p.permission_id == permission && 
                    is_permission_valid(p)
                })
            })
    })
}

fn is_permission_valid(permission: &AdminPermission) -> bool {
    match &permission.scope {
        PermissionScope::Temporary(expires_at) => time() < *expires_at,
        _ => true,
    }
}

fn is_admin(user_id: &str) -> bool {
    ADMINS.with(|admins| {
        admins.borrow().contains_key(user_id)
    })
}

fn get_admin_count() -> u32 {
    ADMINS.with(|admins| admins.borrow().len() as u32)
}

fn calculate_platform_health_score(
    user_count: u32,
    aletheian_count: u32,
    pending_escalations: u32,
) -> f64 {
    // Simple health score calculation
    let user_aletheian_ratio = if aletheian_count > 0 {
        user_count as f64 / aletheian_count as f64
    } else {
        0.0
    };

    let escalation_pressure = if user_count > 0 {
        pending_escalations as f64 / user_count as f64
    } else {
        0.0
    };

    // Ideal ratio is around 20:1 users to aletheians
    let ratio_score = if user_aletheian_ratio > 0.0 {
        1.0 - (user_aletheian_ratio - 20.0).abs() / 20.0
    } else {
        0.0
    }.max(0.0).min(1.0);

    let escalation_score = (1.0 - escalation_pressure * 100.0).max(0.0).min(1.0);

    (ratio_score * 0.6 + escalation_score * 0.4) * 100.0
}

fn generate_action_id() -> String {
    format!("admin_action_{}_{}", time(), ic_cdk::api::id())
}

fn generate_proposal_id() -> String {
    format!("proposal_{}_{}", time(), ic_cdk::api::id())
}

// Legacy functions for compatibility
#[update]
fn create_admin_action(
    admin_id: String,
    action_type: AdminActionType,
    target_id: String,
    reason: String,
) -> Result<AdminAction> {
    create_admin_action_internal(admin_id, action_type, target_id, reason, None, false)
}

#[query]
fn get_admin_action(action_id: String) -> Result<AdminAction> {
    match ADMIN_ACTIONS.with(|actions| actions.borrow().get(&action_id)) {
        Some(action) => Ok(action),
        None => Err(ApiError {
            code: 404,
            message: "Admin action not found".to_string(),
        }),
    }
}

#[query]
fn get_admin_actions_by_admin(admin_id: String) -> Vec<AdminAction> {
    ADMIN_ACTIONS.with(|actions| {
        actions
            .borrow()
            .iter()
            .filter(|(_, action)| action.admin_id == admin_id)
            .map(|(_, action)| action)
            .collect()
    })
}

#[query]
fn get_recent_admin_actions(limit: Option<u32>) -> Vec<AdminAction> {
    let limit = limit.unwrap_or(50).min(100) as usize;

    let mut actions: Vec<AdminAction> = ADMIN_ACTIONS.with(|actions_map| {
        actions_map
            .borrow()
            .iter()
            .map(|(_, action)| action)
            .collect()
    });

    actions.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    actions.truncate(limit);
    actions
}

#[update]
fn add_admin(user_id: String, admin_id: String) -> Result<()> {
    let caller = ic_cdk::caller();
    let caller_id = caller.to_text();
    
    if !is_admin(&caller_id) {
        return Err(ApiError {
            code: 403,
            message: "Insufficient permissions".to_string(),
        });
    }

    let admin_user = User {
        id: user_id.clone(),
        email: format!("{}@aletheia.com", user_id),
        role: UserRole::Admin,
        created_at: time(),
        is_active: true,
    };

    ADMINS.with(|admins| {
        admins.borrow_mut().insert(user_id.clone(), admin_user);
    });

    // Grant basic permissions
    ADMIN_PERMISSIONS.with(|permissions| {
        permissions.borrow_mut().insert(
            user_id,
            vec![AdminPermission {
                permission_id: "view_analytics".to_string(),
                name: "Analytics Access".to_string(),
                description: "View platform analytics and reports".to_string(),
                scope: PermissionScope::Global,
                granted_at: time(),
                granted_by: caller_id,
            }]
        );
    });

    Ok(())
}

#[update]
fn remove_admin(user_id: String, admin_id: String) -> Result<()> {
    let caller = ic_cdk::caller();
    let caller_id = caller.to_text();
    
    if !is_admin(&caller_id) {
        return Err(ApiError {
            code: 403,
            message: "Insufficient permissions".to_string(),
        });
    }

    let is_owner = OWNER.with(|owner| {
        owner.borrow().map_or(false, |o| o.to_text() == user_id)
    });
    
    if is_owner {
        return Err(ApiError {
            code: 400,
            message: "Cannot remove owner".to_string(),
        });
    }

    ADMINS.with(|admins| {
        admins.borrow_mut().remove(&user_id);
    });

    ADMIN_PERMISSIONS.with(|permissions| {
        permissions.borrow_mut().remove(&user_id);
    });

    Ok(())
}

#[query]
fn get_all_admins() -> Vec<User> {
    ADMINS.with(|admins| {
        admins
            .borrow()
            .iter()
            .map(|(_, admin)| admin)
            .collect()
    })
}
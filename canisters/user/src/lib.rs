use ic_cdk::api::time;
use ic_cdk_macros::{init, post_upgrade, pre_upgrade, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    DefaultMemoryImpl, StableBTreeMap,
};
use shared::{ApiError, Result, User, UserProgress, UserRole};
use std::cell::RefCell;
use std::collections::HashMap;

type Memory = VirtualMemory<DefaultMemoryImpl>;

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct UserProfile {
    user_id: String,
    display_name: Option<String>,
    bio: Option<String>,
    avatar_url: Option<String>,
    preferences: UserPreferences,
    privacy_settings: PrivacySettings,
    created_at: u64,
    last_updated: u64,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct UserPreferences {
    email_notifications: bool,
    claim_status_updates: bool,
    weekly_digest: bool,
    learning_reminders: bool,
    preferred_categories: Vec<String>,
    difficulty_preference: u8,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct PrivacySettings {
    profile_visibility: ProfileVisibility,
    show_progress_publicly: bool,
    show_claim_history: bool,
    allow_direct_messages: bool,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
enum ProfileVisibility {
    Public,
    FriendsOnly,
    Private,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct UserReputationMetrics {
    user_id: String,
    claim_submission_quality: f64,
    escalation_success_rate: f64,
    learning_engagement_score: f64,
    community_contribution_score: f64,
    overall_reputation: f64,
    reputation_history: Vec<ReputationEvent>,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct ReputationEvent {
    event_type: ReputationEventType,
    impact: f64,
    reason: String,
    timestamp: u64,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
enum ReputationEventType {
    ClaimSubmitted,
    ClaimVerified,
    EscalationWon,
    EscalationLost,
    LearningMilestone,
    CommunityContribution,
    PenaltyApplied,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct RoleLinkage {
    user_id: String,
    primary_role: UserRole,
    linked_aletheian_id: Option<String>,
    linked_admin_permissions: Vec<String>,
    role_history: Vec<RoleChange>,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct RoleChange {
    from_role: UserRole,
    to_role: UserRole,
    changed_at: u64,
    changed_by: String,
    reason: String,
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static USER_PROFILES: RefCell<StableBTreeMap<String, User, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))),
        )
    );

    static USER_PROGRESS: RefCell<StableBTreeMap<String, UserProgress, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(1))),
        )
    );

    static DETAILED_USER_PROFILES: RefCell<StableBTreeMap<String, UserProfile, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(2))),
        )
    );

    static USER_REPUTATION_METRICS: RefCell<StableBTreeMap<String, UserReputationMetrics, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(3))),
        )
    );

    static ROLE_LINKAGES: RefCell<StableBTreeMap<String, RoleLinkage, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(4))),
        )
    );
}

#[init]
fn init() {
    ic_cdk::println!("User canister initialized");
}

#[pre_upgrade]
fn pre_upgrade() {
    ic_cdk::println!("User canister pre-upgrade");
}

#[post_upgrade]
fn post_upgrade() {
    ic_cdk::println!("User canister post-upgrade");
}

// Full Profile Management

#[update]
fn create_user_profile(user: User) -> Result<User> {
    USER_PROFILES.with(|profiles| {
        profiles.borrow_mut().insert(user.id.clone(), user.clone());
    });

    // Initialize user progress
    let progress = UserProgress {
        user_id: user.id.clone(),
        total_xp: 0,
        level: 1,
        completed_scenarios: Vec::new(),
        milestones_achieved: Vec::new(),
        current_streak: 0,
        best_streak: 0,
    };

    USER_PROGRESS.with(|progress_map| {
        progress_map.borrow_mut().insert(user.id.clone(), progress);
    });

    // Initialize detailed profile
    let detailed_profile = UserProfile {
        user_id: user.id.clone(),
        display_name: None,
        bio: None,
        avatar_url: None,
        preferences: UserPreferences {
            email_notifications: true,
            claim_status_updates: true,
            weekly_digest: false,
            learning_reminders: true,
            preferred_categories: Vec::new(),
            difficulty_preference: 1,
        },
        privacy_settings: PrivacySettings {
            profile_visibility: ProfileVisibility::Public,
            show_progress_publicly: true,
            show_claim_history: false,
            allow_direct_messages: true,
        },
        created_at: time(),
        last_updated: time(),
    };

    DETAILED_USER_PROFILES.with(|profiles| {
        profiles.borrow_mut().insert(user.id.clone(), detailed_profile);
    });

    // Initialize reputation metrics
    let reputation_metrics = UserReputationMetrics {
        user_id: user.id.clone(),
        claim_submission_quality: 0.5,
        escalation_success_rate: 0.0,
        learning_engagement_score: 0.0,
        community_contribution_score: 0.0,
        overall_reputation: 0.5,
        reputation_history: Vec::new(),
    };

    USER_REPUTATION_METRICS.with(|metrics| {
        metrics.borrow_mut().insert(user.id.clone(), reputation_metrics);
    });

    // Initialize role linkage
    let role_linkage = RoleLinkage {
        user_id: user.id.clone(),
        primary_role: user.role.clone(),
        linked_aletheian_id: None,
        linked_admin_permissions: Vec::new(),
        role_history: Vec::new(),
    };

    ROLE_LINKAGES.with(|linkages| {
        linkages.borrow_mut().insert(user.id.clone(), role_linkage);
    });

    Ok(user)
}

#[update]
fn update_detailed_profile(
    user_id: String,
    display_name: Option<String>,
    bio: Option<String>,
    avatar_url: Option<String>,
    preferences: Option<UserPreferences>,
    privacy_settings: Option<PrivacySettings>,
) -> Result<UserProfile> {
    let mut profile = match DETAILED_USER_PROFILES.with(|profiles| profiles.borrow().get(&user_id)) {
        Some(profile) => profile,
        None => return Err(ApiError {
            code: 404,
            message: "User profile not found".to_string(),
        }),
    };

    // Update fields if provided
    if let Some(name) = display_name {
        profile.display_name = Some(name);
    }
    if let Some(bio_text) = bio {
        profile.bio = Some(bio_text);
    }
    if let Some(avatar) = avatar_url {
        profile.avatar_url = Some(avatar);
    }
    if let Some(prefs) = preferences {
        profile.preferences = prefs;
    }
    if let Some(privacy) = privacy_settings {
        profile.privacy_settings = privacy;
    }

    profile.last_updated = time();

    DETAILED_USER_PROFILES.with(|profiles| {
        profiles.borrow_mut().insert(user_id, profile.clone());
    });

    Ok(profile)
}

#[query]
fn get_detailed_profile(user_id: String) -> Result<UserProfile> {
    match DETAILED_USER_PROFILES.with(|profiles| profiles.borrow().get(&user_id)) {
        Some(profile) => Ok(profile),
        None => Err(ApiError {
            code: 404,
            message: "Detailed profile not found".to_string(),
        }),
    }
}

// Reputation Metrics Management

#[update]
fn update_user_reputation(
    user_id: String,
    event_type: ReputationEventType,
    impact: f64,
    reason: String,
) -> Result<UserReputationMetrics> {
    let mut metrics = match USER_REPUTATION_METRICS.with(|metrics_map| metrics_map.borrow().get(&user_id)) {
        Some(metrics) => metrics,
        None => return Err(ApiError {
            code: 404,
            message: "User reputation metrics not found".to_string(),
        }),
    };

    // Create reputation event
    let event = ReputationEvent {
        event_type: event_type.clone(),
        impact,
        reason,
        timestamp: time(),
    };

    metrics.reputation_history.push(event);

    // Update specific metrics based on event type
    match event_type {
        ReputationEventType::ClaimSubmitted => {
            metrics.claim_submission_quality = (metrics.claim_submission_quality + impact).max(0.0).min(1.0);
        }
        ReputationEventType::EscalationWon => {
            let total_escalations = metrics.reputation_history
                .iter()
                .filter(|e| matches!(e.event_type, ReputationEventType::EscalationWon | ReputationEventType::EscalationLost))
                .count() as f64;
            let won_escalations = metrics.reputation_history
                .iter()
                .filter(|e| matches!(e.event_type, ReputationEventType::EscalationWon))
                .count() as f64;
            
            metrics.escalation_success_rate = if total_escalations > 0.0 {
                won_escalations / total_escalations
            } else {
                0.0
            };
        }
        ReputationEventType::LearningMilestone => {
            metrics.learning_engagement_score = (metrics.learning_engagement_score + impact).max(0.0).min(1.0);
        }
        ReputationEventType::CommunityContribution => {
            metrics.community_contribution_score = (metrics.community_contribution_score + impact).max(0.0).min(1.0);
        }
        _ => {}
    }

    // Recalculate overall reputation
    metrics.overall_reputation = (
        metrics.claim_submission_quality * 0.3 +
        metrics.escalation_success_rate * 0.2 +
        metrics.learning_engagement_score * 0.25 +
        metrics.community_contribution_score * 0.25
    ).max(0.0).min(1.0);

    USER_REPUTATION_METRICS.with(|metrics_map| {
        metrics_map.borrow_mut().insert(user_id, metrics.clone());
    });

    Ok(metrics)
}

#[query]
fn get_user_reputation_metrics(user_id: String) -> Result<UserReputationMetrics> {
    match USER_REPUTATION_METRICS.with(|metrics| metrics.borrow().get(&user_id)) {
        Some(metrics) => Ok(metrics),
        None => Err(ApiError {
            code: 404,
            message: "User reputation metrics not found".to_string(),
        }),
    }
}

// Role-based Linkage Management

#[update]
fn link_user_to_aletheian(user_id: String, aletheian_id: String) -> Result<RoleLinkage> {
    let mut linkage = match ROLE_LINKAGES.with(|linkages| linkages.borrow().get(&user_id)) {
        Some(linkage) => linkage,
        None => return Err(ApiError {
            code: 404,
            message: "User role linkage not found".to_string(),
        }),
    };

    // Update role to Aletheian
    let role_change = RoleChange {
        from_role: linkage.primary_role.clone(),
        to_role: UserRole::Aletheian,
        changed_at: time(),
        changed_by: ic_cdk::caller().to_text(),
        reason: "Aletheian application approved".to_string(),
    };

    linkage.primary_role = UserRole::Aletheian;
    linkage.linked_aletheian_id = Some(aletheian_id);
    linkage.role_history.push(role_change);

    ROLE_LINKAGES.with(|linkages| {
        linkages.borrow_mut().insert(user_id, linkage.clone());
    });

    Ok(linkage)
}

#[update]
fn grant_admin_permissions(
    user_id: String,
    permissions: Vec<String>,
    granted_by: String,
) -> Result<RoleLinkage> {
    let mut linkage = match ROLE_LINKAGES.with(|linkages| linkages.borrow().get(&user_id)) {
        Some(linkage) => linkage,
        None => return Err(ApiError {
            code: 404,
            message: "User role linkage not found".to_string(),
        }),
    };

    // Add new permissions
    for permission in permissions {
        if !linkage.linked_admin_permissions.contains(&permission) {
            linkage.linked_admin_permissions.push(permission);
        }
    }

    // Update role if user gains admin permissions
    if !linkage.linked_admin_permissions.is_empty() && linkage.primary_role != UserRole::Admin {
        let role_change = RoleChange {
            from_role: linkage.primary_role.clone(),
            to_role: UserRole::Admin,
            changed_at: time(),
            changed_by: granted_by,
            reason: "Admin permissions granted".to_string(),
        };

        linkage.primary_role = UserRole::Admin;
        linkage.role_history.push(role_change);
    }

    ROLE_LINKAGES.with(|linkages| {
        linkages.borrow_mut().insert(user_id, linkage.clone());
    });

    Ok(linkage)
}

#[query]
fn get_user_role_linkage(user_id: String) -> Result<RoleLinkage> {
    match ROLE_LINKAGES.with(|linkages| linkages.borrow().get(&user_id)) {
        Some(linkage) => Ok(linkage),
        None => Err(ApiError {
            code: 404,
            message: "User role linkage not found".to_string(),
        }),
    }
}

#[query]
fn get_users_by_role(role: UserRole) -> Vec<User> {
    ROLE_LINKAGES.with(|linkages| {
        linkages
            .borrow()
            .iter()
            .filter(|(_, linkage)| linkage.primary_role == role)
            .filter_map(|(user_id, _)| {
                USER_PROFILES.with(|profiles| profiles.borrow().get(user_id))
            })
            .collect()
    })
}

#[query]
fn get_aletheian_users() -> Vec<(User, String)> {
    ROLE_LINKAGES.with(|linkages| {
        linkages
            .borrow()
            .iter()
            .filter(|(_, linkage)| linkage.primary_role == UserRole::Aletheian)
            .filter_map(|(user_id, linkage)| {
                USER_PROFILES.with(|profiles| {
                    profiles.borrow().get(user_id).map(|user| {
                        (user, linkage.linked_aletheian_id.clone().unwrap_or_default())
                    })
                })
            })
            .collect()
    })
}

// Enhanced Analytics and Insights

#[query]
fn get_user_analytics(user_id: String) -> Result<HashMap<String, f64>> {
    let mut analytics = HashMap::new();
    
    // Get user progress
    let progress = get_user_progress(user_id.clone())?;
    analytics.insert("total_xp".to_string(), progress.total_xp as f64);
    analytics.insert("level".to_string(), progress.level as f64);
    analytics.insert("completed_scenarios".to_string(), progress.completed_scenarios.len() as f64);
    analytics.insert("current_streak".to_string(), progress.current_streak as f64);
    analytics.insert("best_streak".to_string(), progress.best_streak as f64);
    
    // Get reputation metrics
    if let Ok(reputation) = get_user_reputation_metrics(user_id.clone()) {
        analytics.insert("overall_reputation".to_string(), reputation.overall_reputation);
        analytics.insert("claim_quality".to_string(), reputation.claim_submission_quality);
        analytics.insert("escalation_success".to_string(), reputation.escalation_success_rate);
        analytics.insert("learning_engagement".to_string(), reputation.learning_engagement_score);
    }
    
    // Calculate activity metrics
    let days_since_creation = if let Ok(profile) = get_detailed_profile(user_id) {
        (time() - profile.created_at) / (24 * 60 * 60 * 1_000_000_000)
    } else {
        1
    };
    
    analytics.insert("days_active".to_string(), days_since_creation as f64);
    analytics.insert("scenarios_per_day".to_string(), 
        progress.completed_scenarios.len() as f64 / days_since_creation.max(1) as f64);
    
    Ok(analytics)
}

#[query]
fn get_platform_user_stats() -> HashMap<String, u32> {
    let mut stats = HashMap::new();
    
    let all_users: Vec<User> = USER_PROFILES.with(|profiles| {
        profiles.borrow().iter().map(|(_, user)| user).collect()
    });
    
    stats.insert("total_users".to_string(), all_users.len() as u32);
    stats.insert("active_users".to_string(), 
        all_users.iter().filter(|u| u.is_active).count() as u32);
    
    // Role breakdown
    let role_counts = ROLE_LINKAGES.with(|linkages| {
        let mut counts = HashMap::new();
        for (_, linkage) in linkages.borrow().iter() {
            let role_str = format!("{:?}", linkage.primary_role);
            *counts.entry(role_str).or_insert(0u32) += 1;
        }
        counts
    });
    
    for (role, count) in role_counts {
        stats.insert(format!("role_{}", role.to_lowercase()), count);
    }
    
    stats
}

#[query]
fn get_user_profile(user_id: String) -> Result<User> {
    match USER_PROFILES.with(|profiles| profiles.borrow().get(&user_id)) {
        Some(user) => Ok(user),
        None => Err(ApiError {
            code: 404,
            message: "User profile not found".to_string(),
        }),
    }
}

#[update]
fn update_user_profile(user: User) -> Result<User> {
    if !USER_PROFILES.with(|profiles| profiles.borrow().contains_key(&user.id)) {
        return Err(ApiError {
            code: 404,
            message: "User profile not found".to_string(),
        });
    }

    USER_PROFILES.with(|profiles| {
        profiles.borrow_mut().insert(user.id.clone(), user.clone());
    });

    Ok(user)
}

#[query]
fn get_user_progress(user_id: String) -> Result<UserProgress> {
    match USER_PROGRESS.with(|progress| progress.borrow().get(&user_id)) {
        Some(progress) => Ok(progress),
        None => Err(ApiError {
            code: 404,
            message: "User progress not found".to_string(),
        }),
    }
}

#[update]
fn update_user_progress(progress: UserProgress) -> Result<UserProgress> {
    USER_PROGRESS.with(|progress_map| {
        progress_map.borrow_mut().insert(progress.user_id.clone(), progress.clone());
    });

    Ok(progress)
}

#[query]
fn list_users(limit: Option<u32>, offset: Option<u32>) -> Vec<User> {
    let limit = limit.unwrap_or(50).min(100) as usize;
    let offset = offset.unwrap_or(0) as usize;

    USER_PROFILES.with(|profiles| {
        profiles
            .borrow()
            .iter()
            .skip(offset)
            .take(limit)
            .map(|(_, user)| user)
            .collect()
    })
}
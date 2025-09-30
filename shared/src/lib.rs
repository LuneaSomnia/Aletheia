use candid::{CandidType, Deserialize};
use serde::Serialize;

#[derive(CandidType, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum UserRole {
    User,
    Aletheian,
    Admin,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct User {
    pub id: String,
    pub email: String,
    pub role: UserRole,
    pub created_at: u64,
    pub is_active: bool,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct AletheianProfile {
    pub user_id: String,
    pub specializations: Vec<String>,
    pub reputation_score: f64,
    pub total_claims_processed: u32,
    pub accuracy_rate: f64,
    pub rank: AletheianRank,
    pub badges: Vec<String>,
    pub warnings: u32,
    pub is_approved: bool,
    pub stripe_account_id: Option<String>,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum AletheianRank {
    Novice,
    Apprentice,
    Journeyman,
    Expert,
    Master,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct Claim {
    pub id: String,
    pub user_id: String,
    pub content: String,
    pub source: Option<String>,
    pub context: Option<String>,
    pub category: ClaimCategory,
    pub media_urls: Vec<String>,
    pub status: ClaimStatus,
    pub created_at: u64,
    pub assigned_aletheian: Option<String>,
    pub verdict: Option<Verdict>,
    pub flagged: bool,
    pub version: u32,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum ClaimCategory {
    Politics,
    Health,
    Science,
    Technology,
    Environment,
    Economics,
    Social,
    Other,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum ClaimStatus {
    Submitted,
    Assigned,
    InProgress,
    Completed,
    Escalated,
    Flagged,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct Verdict {
    pub id: String,
    pub claim_id: String,
    pub aletheian_id: String,
    pub category: VerdictCategory,
    pub confidence_score: f64,
    pub evidence: Vec<Evidence>,
    pub summary: String,
    pub reasoning: String,
    pub created_at: u64,
    pub version: u32,
    pub flagged: bool,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum VerdictCategory {
    True,
    False,
    PartiallyTrue,
    Misleading,
    Unverifiable,
    SatireParody,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct Evidence {
    pub source_url: String,
    pub description: String,
    pub credibility_score: f64,
    pub relevance_score: f64,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct FactLedgerEntry {
    pub id: String,
    pub claim_hash: String,
    pub verdict: Verdict,
    pub similar_claims: Vec<String>,
    pub created_at: u64,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct Escalation {
    pub id: String,
    pub claim_id: String,
    pub escalated_by: String,
    pub reason: EscalationReason,
    pub description: String,
    pub status: EscalationStatus,
    pub created_at: u64,
    pub resolved_at: Option<u64>,
    pub resolution: Option<String>,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum EscalationReason {
    DisagreeWithVerdict,
    InappropriateContent,
    BiasedAnalysis,
    InsufficientEvidence,
    TechnicalIssue,
    Other,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum EscalationStatus {
    Open,
    UnderReview,
    Resolved,
    Dismissed,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct LearningScenario {
    pub id: String,
    pub title: String,
    pub description: String,
    pub claim_text: String,
    pub correct_verdict: VerdictCategory,
    pub difficulty_level: u8,
    pub category: ClaimCategory,
    pub xp_reward: u32,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct UserProgress {
    pub user_id: String,
    pub total_xp: u32,
    pub level: u32,
    pub completed_scenarios: Vec<String>,
    pub milestones_achieved: Vec<String>,
    pub current_streak: u32,
    pub best_streak: u32,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct PaymentRecord {
    pub id: String,
    pub aletheian_id: String,
    pub amount: f64,
    pub commission: f64,
    pub net_amount: f64,
    pub stripe_payment_intent_id: String,
    pub status: PaymentStatus,
    pub created_at: u64,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum PaymentStatus {
    Pending,
    Completed,
    Failed,
    Refunded,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct ApiError {
    pub code: u32,
    pub message: String,
}

pub type Result<T> = std::result::Result<T, ApiError>;

// Assignment tier for 3-tier system
#[derive(CandidType, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum AssignmentTier {
    Initial,      // Tier 1: Initial verification (Apprentice+)
    MiniEscalation, // Tier 2: Peer review (Journeyman+)
    Escalation,   // Tier 3: Senior review (Expert+)
}

// Enhanced error types for better error handling
#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
    pub code: String,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug)]
pub struct SystemHealth {
    pub canister_id: String,
    pub status: HealthStatus,
    pub last_heartbeat: u64,
    pub error_count: u32,
    pub memory_usage: f64,
}

#[derive(CandidType, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum HealthStatus {
    Healthy,
    Warning,
    Critical,
    Offline,
}
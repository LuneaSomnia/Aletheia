# Aletheia Architecture Documentation

## Overview

Aletheia is built on the Internet Computer Protocol (ICP) using a microservices architecture with Rust canisters for the backend and a Next.js frontend. The platform implements a sophisticated 3-tier assignment system for claim verification.

## 3-Tier Assignment System

### Tier 1: Initial Verification
**Purpose**: Primary fact-checking and verdict submission
**Eligibility**: Apprentice+ Aletheians with matching specializations
**Assignment Logic**:
- Automatic assignment based on specialization matching
- Load balancing across qualified Aletheians
- Maximum 5 active claims per Aletheian
- 72-hour completion deadline

**Selection Criteria**:
1. Aletheian rank: Apprentice or higher
2. Specialization match with claim category
3. Current workload (< 5 active claims)
4. Reputation score (higher preferred for tie-breaking)

### Tier 2: Mini-Escalation (Peer Review)
**Purpose**: Quality assurance and peer validation
**Eligibility**: Journeyman+ Aletheians
**Trigger Conditions**:
- Confidence score < 70%
- Random sampling (10% of all verdicts)
- Controversial categories (Politics, Health)

**Assignment Logic**:
- Expertise-based selection
- Prioritize accuracy rate and reputation
- 48-hour review deadline

### Tier 3: Escalation Review
**Purpose**: Final arbitration and dispute resolution
**Eligibility**: Expert+ Aletheians and Senior Admins
**Trigger Conditions**:
- User-initiated escalations
- Disputed verdicts from Tier 2
- Administrative override requirements

**Assignment Logic**:
- Highest expertise and accuracy prioritized
- Senior admin involvement for policy disputes
- 48-hour resolution deadline

## Canister Architecture

### Auth Canister
**Enhanced Security Features**:
- Password hashing with salt and iterations
- Session management with expiry tracking
- Password reset token system
- Multi-factor authentication support (planned)

**Key Functions**:
- `register_user()`: Enhanced validation and security
- `login()`: Session creation with expiry
- `change_password()`: Secure password updates
- `cleanup_expired_sessions_all()`: Maintenance function

### Claim Canister
**3-Tier Integration**:
- Automatic tier 1 assignment on submission
- Peer review triggering for quality assurance
- Escalation handling with tier 3 assignment

**Enhanced Features**:
- Version tracking for all claim updates
- Robust input validation
- Status transition validation
- Workload balancing algorithms

**Key Functions**:
- `submit_claim()`: Enhanced validation and auto-assignment
- `assign_claim_manual()`: Manual assignment with tier specification
- `escalate_claim()`: Tier 3 escalation triggering
- `get_available_claims_for_aletheian()`: Personalized claim matching

### Fact Ledger Canister
**Immutability Guarantees**:
- Append-only storage with immutability flags
- Version history tracking
- Tamper detection and prevention

**Search Capabilities**:
- Keyword-based search indexing
- Category-based filtering
- Confidence range queries
- Similarity matching algorithms

**Key Functions**:
- `add_fact_entry()`: Immutable fact storage
- `search_facts_by_keywords()`: Advanced search
- `verify_entry_immutability()`: Integrity checking
- `get_entry_history()`: Version tracking

### Admin Canister
**Governance System**:
- Proposal creation and voting
- Granular permission management
- Escalation governance workflows
- Platform health monitoring

**Enhanced Moderation**:
- Bulk content moderation
- Automated escalation handling
- Performance analytics
- Admin action auditing

**Key Functions**:
- `handle_escalation_governance()`: Escalation management
- `create_governance_proposal()`: Democratic governance
- `bulk_moderate_content()`: Efficient moderation
- `get_platform_stats()`: Health monitoring

### Escalation Canister
**Workflow Management**:
- Automated assignment based on escalation type
- Response tracking and threading
- Performance metrics and analytics
- Stale escalation cleanup

**Key Functions**:
- `create_escalation()`: Enhanced validation and auto-assignment
- `respond_to_escalation()`: Structured response system
- `get_escalation_metrics()`: Performance tracking
- `auto_dismiss_stale_escalations()`: Maintenance

## Data Flow

### Claim Submission Flow
1. User submits claim via frontend
2. Claim canister validates input and creates claim
3. Automatic tier 1 assignment triggered
4. Qualified Aletheian selected via load balancing
5. Claim assigned with 72-hour deadline

### Verification Flow
1. Aletheian receives assignment notification
2. Aletheian analyzes claim and submits verdict
3. System checks if peer review is needed (tier 2)
4. If triggered, qualified peer reviewer assigned
5. Final verdict published to fact ledger

### Escalation Flow
1. User initiates escalation with reason
2. Escalation canister validates and creates escalation
3. Automatic tier 3 assignment based on escalation type
4. Expert Aletheian or Admin reviews case
5. Resolution or dismissal with detailed reasoning

## Security Considerations

### Authentication
- Salted password hashing with configurable iterations
- Session tokens with expiry and activity tracking
- Password reset with time-limited tokens
- Automatic cleanup of expired sessions

### Data Integrity
- Immutable fact storage with tamper detection
- Version tracking for all claim updates
- Audit trails for all administrative actions
- Cryptographic hashing for claim deduplication

### Access Control
- Role-based permissions with granular controls
- Tier-based assignment restrictions
- Admin permission management
- Owner-only sensitive operations

## Performance Optimizations

### Indexing Strategy
- Keyword-based search indexes
- Category-based claim grouping
- Hash-based similarity matching
- Confidence score range queries

### Load Balancing
- Workload tracking per Aletheian
- Automatic assignment distribution
- Deadline-based priority queuing
- Expertise-based matching

### Caching Strategy
- Session caching for frequent validation
- Claim status caching for dashboard views
- Search result caching for common queries
- Statistics caching for analytics

## Monitoring and Analytics

### Platform Health Metrics
- User to Aletheian ratio monitoring
- Escalation rate tracking
- Average resolution times
- Quality score distributions

### Performance Metrics
- Assignment success rates
- Deadline adherence tracking
- Aletheian workload distribution
- System response times

## Future Enhancements

### Planned Features
- Machine learning for assignment optimization
- Advanced similarity algorithms
- Real-time notification system
- Mobile application support

### Scalability Considerations
- Horizontal canister scaling
- Cross-canister communication optimization
- Data partitioning strategies
- Load balancer implementation
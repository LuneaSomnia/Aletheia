# Aletheian Selection System Implementation

## Overview

I have implemented a sophisticated 3-Aletheian selection system for the Aletheia decentralized fact-checking platform based on the detailed requirements provided. The system ensures that exactly 3 Aletheians are selected for each claim verification, with different criteria for initial verification, mini-escalations, and major escalations.

## Key Features Implemented

### 1. Sophisticated Selection Criteria

The system uses multi-factor scoring to select the optimal Aletheians:

- **Accuracy Rate (40% weight)**: Higher accuracy leads to better selection scores
- **Reputation Score (25% weight)**: Based on historical performance
- **Workload Balance (20% weight)**: Lower current workload = higher score
- **Expertise Bonus (10% weight)**: Category-specific expertise badges
- **RP Points Bonus (5% weight)**: Reputation points for ranking progression

### 2. Geographical Distribution Strategy

For initial claim verification, the system implements the requirement:
- **1 Aletheian from the geographical area** of the claim (for local context)
- **2 Aletheians from different locations** (for objectivity and unbiased verification)

### 3. Rank-Based Assignment Tiers

#### Initial Verification (All Ranks - MVP)
- **Junior Aletheians (0-749 RP)**: Can handle text-based claims
- **Senior Aletheians (750-1999 RP)**: Can handle text-based claims  
- **Expert Aletheians (2000-4999 RP)**: Can handle text-based claims

*Note: For MVP, all ranks can handle text claims. Image/video processing reserved for future development.*

#### Mini-Escalation (Senior+ Required)
- **Senior Aletheians only**: Must have expertise badges in the claim category
- **Higher accuracy requirement**: Minimum 80% accuracy rate
- **Lower workload tolerance**: Maximum 2 active claims

#### Major Escalation (Expert Required)
- **Expert Aletheians only**: Must have specific expertise badges
- **Highest accuracy requirement**: Minimum 90% accuracy rate
- **Lowest workload tolerance**: Maximum 1 active claim

#### Flagging Reviews (Expert Required)
- **Expert Aletheians only**: With appropriate category expertise
- **Same criteria as major escalations**: High accuracy, low workload

### 4. Replacement Logic

When an Aletheian declines a claim:
1. System identifies the declined Aletheian
2. Excludes already assigned Aletheians for the same claim
3. Applies same selection criteria to find replacement
4. Maintains the 3-Aletheian requirement

### 5. Workload Management

The system tracks:
- **Daily claim limits**: Prevents overloading
- **Active claim count**: Real-time workload monitoring
- **Geographic distribution**: Ensures global coverage
- **Online status**: Only assigns to available Aletheians

## Implementation Details

### Core Functions

#### `select_three_aletheians_for_claim()`
- Main entry point for 3-Aletheian selection
- Handles all assignment tiers (Initial, MiniEscalation, Escalation)
- Implements geographical distribution strategy
- Returns exactly 3 Aletheian IDs

#### `build_selection_criteria()`
- Creates tier-specific selection criteria
- Sets rank requirements, workload limits, accuracy thresholds
- Configures expertise badge requirements

#### `get_qualified_aletheians_for_criteria()`
- Filters Aletheians based on comprehensive criteria
- Checks approval status, online availability, warnings
- Validates workload capacity and expertise requirements

#### `select_optimal_three_aletheians()`
- Implements the geographical distribution strategy
- Selects 1 local Aletheian (if available) + 2 from different locations
- Uses multi-factor scoring for optimal selection

#### `replace_declined_aletheian()`
- Handles replacement when Aletheians decline assignments
- Excludes already assigned Aletheians
- Maintains selection quality standards

### Enhanced Aletheian Profile

Added new fields to support sophisticated selection:

```rust
pub struct AletheianProfile {
    // ... existing fields ...
    
    // New selection criteria fields
    pub location: String,                    // Geographic location
    pub is_online: bool,                    // Current availability
    pub daily_max_claims: u32,              // Daily workload limit
    pub daily_claims_assigned: u32,         // Current daily workload
    pub last_assignment_date: u64,          // Last assignment timestamp
    pub is_currently_working: bool,         // Currently working on claim
    pub current_claim_id: Option<String>,   // Current claim being worked
    pub expertise_badges: Vec<String>,      // Category-specific expertise
    pub rp_points: u32,                     // Reputation Points (0-4999)
}
```

### Updated Ranking System

Implemented the required RP-based ranking:

```rust
pub enum AletheianRank {
    Junior,    // 0 - 749 RP
    Senior,    // 750 - 1999 RP 
    Expert,    // 2000 - 4999 RP
}
```

## Integration Points

### Claim Submission Flow

1. **User submits claim** → `submit_claim()`
2. **System analyzes complexity** → Determines assignment tier
3. **Selects 3 Aletheians** → `auto_assign_three_aletheians_for_claim()`
4. **Creates assignments** → Individual assignments for each Aletheian
5. **Updates claim status** → Status: Assigned

### Escalation Triggers

#### Mini-Escalation
- Triggered when initial Aletheians disagree
- Selects 3 Senior Aletheians with category expertise
- Pauses original timer until resolution

#### Major Escalation  
- Triggered when Senior Aletheians disagree
- Selects 3 Expert Aletheians with specific expertise
- Escalates to admin if Experts disagree

#### Flagging Reviews
- Triggered when users flag claim verdicts
- Selects 3 Expert Aletheians with appropriate badges
- Reviews new evidence and reasoning

## Error Handling

The system gracefully handles:
- **Insufficient qualified Aletheians**: Queues claims for later assignment
- **Partial availability**: Works with available Aletheians when <3 qualified
- **Geographic limitations**: Falls back to best available if no local Aletheians
- **Workload conflicts**: Excludes overloaded Aletheians
- **Declined assignments**: Automatic replacement with same quality standards

## Performance Considerations

- **Efficient filtering**: Multi-stage filtering reduces computation
- **Caching**: Aletheian profiles cached for quick access
- **Load balancing**: Distributes workload evenly across Aletheians
- **Geographic optimization**: Minimizes assignment conflicts

## Future Enhancements

While the current system is designed for text-based claims (MVP), it's architected to support:

1. **Image processing**: Senior+ Aletheians only
2. **Video processing**: Expert Aletheians only  
3. **Advanced AI integration**: Enhanced expertise matching
4. **Dynamic workload adjustment**: Real-time capacity management
5. **Performance analytics**: Detailed selection metrics

## Testing Scenarios

The system should be tested with:

1. **Normal operation**: 3 qualified Aletheians available
2. **Limited availability**: <3 qualified Aletheians
3. **Geographic constraints**: No local Aletheians available
4. **Workload conflicts**: All Aletheians at capacity
5. **Escalation scenarios**: Disagreement resolution flows
6. **Replacement logic**: Declined assignment handling
7. **Edge cases**: Empty Aletheian database, network failures

## Conclusion

This sophisticated 3-Aletheian selection system ensures high-quality fact-checking by:
- Selecting the most qualified Aletheians for each assignment tier
- Maintaining geographical diversity for unbiased verification
- Balancing workload across the Aletheian network
- Providing robust error handling and replacement logic
- Supporting the full escalation and flagging workflows

The system is designed to scale with the platform while maintaining the quality and integrity standards required for reliable fact-checking.

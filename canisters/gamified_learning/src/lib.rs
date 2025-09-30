use ic_cdk::api::time;
use ic_cdk_macros::{init, post_upgrade, pre_upgrade, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    DefaultMemoryImpl, StableBTreeMap,
};
use shared::{ApiError, Result, LearningScenario, UserProgress, ClaimCategory, VerdictCategory};
use std::cell::RefCell;
use std::collections::HashMap;

type Memory = VirtualMemory<DefaultMemoryImpl>;

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct ScenarioLibrary {
    static_scenarios: Vec<LearningScenario>,
    ai_generated_scenarios: Vec<LearningScenario>,
    last_ai_generation: u64,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct ScoringSystem {
    base_xp: u32,
    difficulty_multiplier: f64,
    accuracy_bonus: u32,
    speed_bonus: u32,
    streak_multiplier: f64,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct LevelProgression {
    level: u32,
    xp_required: u32,
    xp_to_next: u32,
    unlocked_features: Vec<String>,
    level_rewards: Vec<String>,
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize, Clone, Debug)]
struct DetailedScenarioResult {
    scenario_id: String,
    user_verdict: VerdictCategory,
    correct_verdict: VerdictCategory,
    is_correct: bool,
    base_xp: u32,
    bonus_xp: u32,
    total_xp_earned: u32,
    time_taken_seconds: u64,
    accuracy_streak: u32,
    level_before: u32,
    level_after: u32,
    level_up: bool,
    new_milestones: Vec<String>,
    performance_feedback: String,
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static LEARNING_SCENARIOS: RefCell<StableBTreeMap<String, LearningScenario, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(0))),
        )
    );

    static USER_PROGRESS: RefCell<StableBTreeMap<String, UserProgress, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(1))),
        )
    );

    static SCENARIO_LIBRARY: RefCell<ScenarioLibrary> = RefCell::new(ScenarioLibrary {
        static_scenarios: Vec::new(),
        ai_generated_scenarios: Vec::new(),
        last_ai_generation: 0,
    });

    static SCORING_SYSTEM: RefCell<ScoringSystem> = RefCell::new(ScoringSystem {
        base_xp: 100,
        difficulty_multiplier: 1.5,
        accuracy_bonus: 50,
        speed_bonus: 25,
        streak_multiplier: 1.2,
    });

    static USER_SCENARIO_SESSIONS: RefCell<StableBTreeMap<String, u64, Memory>> = RefCell::new(
        StableBTreeMap::init(
            MEMORY_MANAGER.with(|m| m.borrow().get(MemoryId::new(2))),
        )
    );
}

const AI_GENERATION_COOLDOWN: u64 = 24 * 60 * 60 * 1_000_000_000; // 24 hours
const LEVEL_XP_BASE: u32 = 500;
const LEVEL_XP_MULTIPLIER: f64 = 1.5;

#[init]
fn init() {
    ic_cdk::println!("Gamified Learning canister initialized");
    initialize_comprehensive_scenario_library();
}

#[pre_upgrade]
fn pre_upgrade() {
    ic_cdk::println!("Gamified Learning canister pre-upgrade");
}

#[post_upgrade]
fn post_upgrade() {
    ic_cdk::println!("Gamified Learning canister post-upgrade");
}

// Enhanced Scenario Library Management

#[update]
async fn generate_ai_scenarios(
    category: ClaimCategory,
    difficulty_level: u8,
    count: u32,
) -> Result<Vec<LearningScenario>> {
    let current_time = time();
    let last_generation = SCENARIO_LIBRARY.with(|lib| lib.borrow().last_ai_generation);
    
    // Check cooldown
    if current_time - last_generation < AI_GENERATION_COOLDOWN {
        return Err(ApiError {
            code: 429,
            message: "AI generation cooldown active".to_string(),
        });
    }
    
    let mut generated_scenarios = Vec::new();
    
    for i in 0..count.min(5) { // Max 5 scenarios per request
        // Call AI service to generate scenario
        let ai_result = ic_cdk::call::<(String, u8), (Result<serde_json::Value>,)>(
            ic_cdk::export::Principal::from_text("rdmx6-jaaaa-aaaah-qcaiq-cai").unwrap(),
            "generate_learning_scenario",
            (format!("{:?}", category), difficulty_level)
        ).await;
        
        match ai_result {
            Ok((Ok(scenario_data),)) => {
                let scenario = LearningScenario {
                    id: format!("ai_scenario_{}_{}", category as u8, time() + i as u64),
                    title: scenario_data.get("title")
                        .and_then(|v| v.as_str())
                        .unwrap_or("AI Generated Scenario")
                        .to_string(),
                    description: scenario_data.get("description")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Practice scenario")
                        .to_string(),
                    claim_text: scenario_data.get("claim")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Sample claim")
                        .to_string(),
                    correct_verdict: parse_verdict_category(
                        scenario_data.get("correctVerdict")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Unverifiable")
                    ),
                    difficulty_level,
                    category: category.clone(),
                    xp_reward: calculate_scenario_xp_reward(difficulty_level),
                };
                
                generated_scenarios.push(scenario);
            }
            _ => continue,
        }
    }
    
    // Update library
    SCENARIO_LIBRARY.with(|lib| {
        let mut library = lib.borrow().clone();
        library.ai_generated_scenarios.extend(generated_scenarios.clone());
        library.last_ai_generation = current_time;
        *lib.borrow_mut() = library;
    });
    
    // Store scenarios
    for scenario in &generated_scenarios {
        LEARNING_SCENARIOS.with(|scenarios| {
            scenarios.borrow_mut().insert(scenario.id.clone(), scenario.clone());
        });
    }
    
    Ok(generated_scenarios)
}

fn parse_verdict_category(verdict_str: &str) -> VerdictCategory {
    match verdict_str {
        "True" => VerdictCategory::True,
        "False" => VerdictCategory::False,
        "PartiallyTrue" => VerdictCategory::PartiallyTrue,
        "Misleading" => VerdictCategory::Misleading,
        "SatireParody" => VerdictCategory::SatireParody,
        _ => VerdictCategory::Unverifiable,
    }
}

fn calculate_scenario_xp_reward(difficulty_level: u8) -> u32 {
    let base_xp = SCORING_SYSTEM.with(|system| system.borrow().base_xp);
    let multiplier = SCORING_SYSTEM.with(|system| system.borrow().difficulty_multiplier);
    
    (base_xp as f64 * multiplier.powi(difficulty_level as i32 - 1)) as u32
}

// Enhanced Scoring and Rewards Logic

#[update]
fn start_scenario_session(user_id: String, scenario_id: String) -> Result<()> {
    let session_key = format!("{}_{}", user_id, scenario_id);
    USER_SCENARIO_SESSIONS.with(|sessions| {
        sessions.borrow_mut().insert(session_key, time());
    });
    Ok(())
}

#[update]
fn create_learning_scenario(
    title: String,
    description: String,
    claim_text: String,
    correct_verdict: VerdictCategory,
    difficulty_level: u8,
    category: ClaimCategory,
    xp_reward: u32,
) -> Result<LearningScenario> {
    let scenario_id = generate_scenario_id();
    
    let scenario = LearningScenario {
        id: scenario_id.clone(),
        title,
        description,
        claim_text,
        correct_verdict,
        difficulty_level,
        category,
        xp_reward,
    };

    LEARNING_SCENARIOS.with(|scenarios| {
        scenarios.borrow_mut().insert(scenario_id, scenario.clone());
    });

    Ok(scenario)
}

#[query]
fn get_learning_scenario(scenario_id: String) -> Result<LearningScenario> {
    match LEARNING_SCENARIOS.with(|scenarios| scenarios.borrow().get(&scenario_id)) {
        Some(scenario) => Ok(scenario),
        None => Err(ApiError {
            code: 404,
            message: "Learning scenario not found".to_string(),
        }),
    }
}

#[query]
fn get_scenarios_by_category(category: ClaimCategory) -> Vec<LearningScenario> {
    LEARNING_SCENARIOS.with(|scenarios| {
        scenarios
            .borrow()
            .iter()
            .filter(|(_, scenario)| scenario.category == category)
            .map(|(_, scenario)| scenario)
            .collect()
    })
}

#[query]
fn get_scenarios_by_difficulty(difficulty_level: u8) -> Vec<LearningScenario> {
    LEARNING_SCENARIOS.with(|scenarios| {
        scenarios
            .borrow()
            .iter()
            .filter(|(_, scenario)| scenario.difficulty_level == difficulty_level)
            .map(|(_, scenario)| scenario)
            .collect()
    })
}

#[query]
fn get_user_progress(user_id: String) -> Result<UserProgress> {
    match USER_PROGRESS.with(|progress| progress.borrow().get(&user_id)) {
        Some(progress) => Ok(progress),
        None => {
            // Create new progress for user
            let new_progress = UserProgress {
                user_id: user_id.clone(),
                total_xp: 0,
                level: 1,
                completed_scenarios: Vec::new(),
                milestones_achieved: Vec::new(),
                current_streak: 0,
                best_streak: 0,
            };
            Ok(new_progress)
        }
    }
}

#[update]
fn complete_scenario(
    user_id: String,
    scenario_id: String,
    user_verdict: VerdictCategory,
) -> Result<DetailedScenarioResult> {
    let scenario = match LEARNING_SCENARIOS.with(|scenarios| scenarios.borrow().get(&scenario_id)) {
        Some(scenario) => scenario,
        None => return Err(ApiError {
            code: 404,
            message: "Learning scenario not found".to_string(),
        }),
    };

    // Calculate time taken
    let session_key = format!("{}_{}", user_id, scenario_id);
    let start_time = USER_SCENARIO_SESSIONS.with(|sessions| {
        sessions.borrow().get(&session_key).unwrap_or(time())
    });
    let time_taken = (time() - start_time) / 1_000_000_000; // Convert to seconds

    let is_correct = user_verdict == scenario.correct_verdict;

    // Update user progress
    let mut progress = USER_PROGRESS.with(|progress_map| {
        progress_map.borrow().get(&user_id).unwrap_or_else(|| UserProgress {
            user_id: user_id.clone(),
            total_xp: 0,
            level: 1,
            completed_scenarios: Vec::new(),
            milestones_achieved: Vec::new(),
            current_streak: 0,
            best_streak: 0,
        })
    });

    let level_before = progress.level;
    
    // Enhanced XP calculation
    let scoring = SCORING_SYSTEM.with(|system| system.borrow().clone());
    let base_xp = scenario.xp_reward;
    
    let mut bonus_xp = 0u32;
    
    if is_correct {
        // Accuracy bonus
        bonus_xp += scoring.accuracy_bonus;
        
        // Speed bonus (if completed within 2 minutes)
        if time_taken <= 120 {
            bonus_xp += scoring.speed_bonus;
        }
        
        // Streak bonus
        progress.current_streak += 1;
        if progress.current_streak > 1 {
            bonus_xp += (bonus_xp as f64 * (scoring.streak_multiplier - 1.0)) as u32;
        }
        
        if progress.current_streak > progress.best_streak {
            progress.best_streak = progress.current_streak;
        }
    } else {
        progress.current_streak = 0;
    }
    
    let total_xp_earned = if is_correct { 
        base_xp + bonus_xp 
    } else { 
        base_xp / 2 // Half XP for incorrect answers
    };

    progress.total_xp += xp_earned;
    
    if !progress.completed_scenarios.contains(&scenario_id) {
        progress.completed_scenarios.push(scenario_id.clone());
    }

    // Calculate new level
    let level_progression = calculate_level_progression(progress.total_xp);
    let level_up = level_progression.level > progress.level;
    progress.level = level_progression.level;

    // Check for new milestones
    let new_milestones = check_comprehensive_milestones(&progress);
    for milestone in &new_milestones {
        if !progress.milestones_achieved.contains(milestone) {
            progress.milestones_achieved.push(milestone.clone());
        }
    }

    USER_PROGRESS.with(|progress_map| {
        progress_map.borrow_mut().insert(user_id, progress.clone());
    });

    // Generate performance feedback
    let performance_feedback = generate_performance_feedback(
        is_correct,
        time_taken,
        progress.current_streak,
        &scenario.difficulty_level,
    );
    
    // Clean up session
    USER_SCENARIO_SESSIONS.with(|sessions| {
        sessions.borrow_mut().remove(&session_key);
    });

    Ok(DetailedScenarioResult {
        scenario_id,
        user_verdict,
        correct_verdict: scenario.correct_verdict,
        is_correct,
        base_xp,
        bonus_xp,
        total_xp_earned,
        time_taken_seconds: time_taken,
        accuracy_streak: progress.current_streak,
        level_before,
        level_after: progress.level,
        level_up,
        new_milestones,
        performance_feedback,
    })
}

fn generate_performance_feedback(
    is_correct: bool,
    time_taken: u64,
    streak: u32,
    difficulty: &u8,
) -> String {
    if is_correct {
        if time_taken <= 60 {
            "Excellent! Quick and accurate response.".to_string()
        } else if streak >= 5 {
            format!("Great job! You're on a {} scenario streak!", streak)
        } else {
            "Well done! Correct analysis.".to_string()
        }
    } else {
        match difficulty {
            1 => "Don't worry, keep practicing the basics!".to_string(),
            2 => "This was tricky - review the evidence carefully.".to_string(),
            3 => "Challenging scenario - even experts find these difficult.".to_string(),
            _ => "Keep learning and improving!".to_string(),
        }
    }
}

// Level Progression System

#[query]
fn calculate_level_progression(total_xp: u32) -> LevelProgression {
    let mut level = 1u32;
    let mut xp_required = 0u32;
    
    // Calculate current level
    while xp_required <= total_xp {
        let next_level_xp = (LEVEL_XP_BASE as f64 * LEVEL_XP_MULTIPLIER.powi(level as i32 - 1)) as u32;
        if xp_required + next_level_xp > total_xp {
            break;
        }
        xp_required += next_level_xp;
        level += 1;
    }
    
    let next_level_xp = (LEVEL_XP_BASE as f64 * LEVEL_XP_MULTIPLIER.powi(level as i32 - 1)) as u32;
    let xp_to_next = xp_required + next_level_xp - total_xp;
    
    let unlocked_features = get_unlocked_features(level);
    let level_rewards = get_level_rewards(level);
    
    LevelProgression {
        level,
        xp_required,
        xp_to_next,
        unlocked_features,
        level_rewards,
    }
}

fn get_unlocked_features(level: u32) -> Vec<String> {
    let mut features = vec!["Basic Scenarios".to_string()];
    
    if level >= 2 {
        features.push("Medium Difficulty Scenarios".to_string());
    }
    if level >= 3 {
        features.push("Leaderboard Access".to_string());
    }
    if level >= 5 {
        features.push("Hard Difficulty Scenarios".to_string());
        features.push("Custom Scenario Requests".to_string());
    }
    if level >= 8 {
        features.push("Expert Mode".to_string());
        features.push("Scenario Creation Tools".to_string());
    }
    if level >= 10 {
        features.push("Mentor Status".to_string());
        features.push("Advanced Analytics".to_string());
    }
    
    features
}

fn get_level_rewards(level: u32) -> Vec<String> {
    let mut rewards = Vec::new();
    
    match level {
        2 => rewards.push("Fact-Checker Badge".to_string()),
        3 => rewards.push("Truth Seeker Title".to_string()),
        5 => rewards.push("Expert Learner Badge".to_string()),
        8 => rewards.push("Master Analyst Title".to_string()),
        10 => rewards.push("Truth Guardian Crown".to_string()),
        _ => {}
    }
    
    rewards
}

// Comprehensive Milestone System

fn check_comprehensive_milestones(progress: &UserProgress) -> Vec<String> {
    let mut milestones = Vec::new();
    
    // Scenario completion milestones
    let scenario_count = progress.completed_scenarios.len();
    if scenario_count >= 1 && !progress.milestones_achieved.contains(&"first_scenario".to_string()) {
        milestones.push("first_scenario".to_string());
    }
    if scenario_count >= 10 && !progress.milestones_achieved.contains(&"scenario_novice".to_string()) {
        milestones.push("scenario_novice".to_string());
    }
    if scenario_count >= 50 && !progress.milestones_achieved.contains(&"scenario_expert".to_string()) {
        milestones.push("scenario_expert".to_string());
    }
    if scenario_count >= 100 && !progress.milestones_achieved.contains(&"scenario_master".to_string()) {
        milestones.push("scenario_master".to_string());
    }
    
    // Streak milestones
    if progress.best_streak >= 5 && !progress.milestones_achieved.contains(&"streak_starter".to_string()) {
        milestones.push("streak_starter".to_string());
    }
    if progress.best_streak >= 10 && !progress.milestones_achieved.contains(&"streak_master".to_string()) {
        milestones.push("streak_master".to_string());
    }
    if progress.best_streak >= 25 && !progress.milestones_achieved.contains(&"streak_legend".to_string()) {
        milestones.push("streak_legend".to_string());
    }
    
    // Level milestones
    if progress.level >= 5 && !progress.milestones_achieved.contains(&"level_5_reached".to_string()) {
        milestones.push("level_5_reached".to_string());
    }
    if progress.level >= 10 && !progress.milestones_achieved.contains(&"level_10_reached".to_string()) {
        milestones.push("level_10_reached".to_string());
    }
    
    // XP milestones
    if progress.total_xp >= 1000 && !progress.milestones_achieved.contains(&"xp_1000".to_string()) {
        milestones.push("xp_1000".to_string());
    }
    if progress.total_xp >= 5000 && !progress.milestones_achieved.contains(&"xp_5000".to_string()) {
        milestones.push("xp_5000".to_string());
    }
    
    milestones
}

// AI Service Integration

#[update]
async fn request_ai_scenario_generation(
    user_id: String,
    preferred_category: Option<ClaimCategory>,
    preferred_difficulty: Option<u8>,
) -> Result<LearningScenario> {
    // Get user progress to determine appropriate difficulty
    let progress = get_user_progress(user_id.clone())?;
    
    let category = preferred_category.unwrap_or_else(|| {
        // Select category based on user's weak areas or random
        ClaimCategory::Other
    });
    
    let difficulty = preferred_difficulty.unwrap_or_else(|| {
        // Calculate appropriate difficulty based on user level
        match progress.level {
            1..=2 => 1,
            3..=5 => 2,
            _ => 3,
        }
    });
    
    let scenarios = generate_ai_scenarios(category, difficulty, 1).await?;
    
    scenarios.into_iter().next().ok_or(ApiError {
        code: 500,
        message: "Failed to generate scenario".to_string(),
    })
}

#[query]
fn get_personalized_scenarios(user_id: String, limit: Option<u32>) -> Vec<LearningScenario> {
    let progress = match get_user_progress(user_id) {
        Ok(p) => p,
        Err(_) => return Vec::new(),
    };
    
    let limit = limit.unwrap_or(10).min(20) as usize;
    let user_level = progress.level;
    
    // Get scenarios appropriate for user level
    let appropriate_difficulty = match user_level {
        1..=2 => vec![1],
        3..=5 => vec![1, 2],
        6..=8 => vec![2, 3],
        _ => vec![1, 2, 3],
    };
    
    let mut scenarios: Vec<LearningScenario> = LEARNING_SCENARIOS.with(|scenarios_map| {
        scenarios_map
            .borrow()
            .iter()
            .filter(|(_, scenario)| {
                appropriate_difficulty.contains(&scenario.difficulty_level) &&
                !progress.completed_scenarios.contains(&scenario.id)
            })
            .map(|(_, scenario)| scenario)
            .collect()
    });
    
    // Sort by difficulty and XP reward
    scenarios.sort_by(|a, b| {
        a.difficulty_level.cmp(&b.difficulty_level)
            .then_with(|| b.xp_reward.cmp(&a.xp_reward))
    });
    
    scenarios.truncate(limit);
    scenarios
}

#[query]
fn get_leaderboard(limit: Option<u32>) -> Vec<LeaderboardEntry> {
    let limit = limit.unwrap_or(10).min(50) as usize;

    let mut entries: Vec<LeaderboardEntry> = USER_PROGRESS.with(|progress_map| {
        progress_map
            .borrow()
            .iter()
            .map(|(_, progress)| LeaderboardEntry {
                user_id: progress.user_id.clone(),
                total_xp: progress.total_xp,
                level: progress.level,
                completed_scenarios: progress.completed_scenarios.len() as u32,
                best_streak: progress.best_streak,
            })
            .collect()
    });

    entries.sort_by(|a, b| b.total_xp.cmp(&a.total_xp));
    entries.truncate(limit);
    entries
}

fn initialize_comprehensive_scenario_library() {
    let scenarios = vec![
        LearningScenario {
            id: "scenario_1".to_string(),
            title: "Climate Change Basics".to_string(),
            description: "Test your knowledge of climate change facts".to_string(),
            claim_text: "Global temperatures have increased by 1.1°C since pre-industrial times".to_string(),
            correct_verdict: VerdictCategory::True,
            difficulty_level: 1,
            category: ClaimCategory::Environment,
            xp_reward: 100,
        },
        LearningScenario {
            id: "scenario_2".to_string(),
            title: "Vaccine Safety".to_string(),
            description: "Learn about vaccine safety and efficacy".to_string(),
            claim_text: "COVID-19 vaccines contain microchips for tracking".to_string(),
            correct_verdict: VerdictCategory::False,
            difficulty_level: 2,
            category: ClaimCategory::Health,
            xp_reward: 150,
        },
        LearningScenario {
            id: "scenario_3".to_string(),
            title: "Economic Statistics".to_string(),
            description: "Understanding economic data and claims".to_string(),
            claim_text: "Unemployment rates are calculated based on people actively seeking work".to_string(),
            correct_verdict: VerdictCategory::PartiallyTrue,
            difficulty_level: 3,
            category: ClaimCategory::Economics,
            xp_reward: 200,
        },
        // Add more comprehensive scenarios
        LearningScenario {
            id: "scenario_4".to_string(),
            title: "Technology Myths".to_string(),
            description: "Debunking common technology misconceptions".to_string(),
            claim_text: "5G networks cause cancer and other health problems".to_string(),
            correct_verdict: VerdictCategory::False,
            difficulty_level: 2,
            category: ClaimCategory::Technology,
            xp_reward: 150,
        },
        LearningScenario {
            id: "scenario_5".to_string(),
            title: "Historical Facts".to_string(),
            description: "Verifying historical claims and events".to_string(),
            claim_text: "The Great Wall of China is visible from space with the naked eye".to_string(),
            correct_verdict: VerdictCategory::False,
            difficulty_level: 1,
            category: ClaimCategory::Other,
            xp_reward: 100,
        },
        LearningScenario {
            id: "scenario_6".to_string(),
            title: "Political Claims".to_string(),
            description: "Analyzing political statements and claims".to_string(),
            claim_text: "Voter turnout in the last election was the highest in history".to_string(),
            correct_verdict: VerdictCategory::PartiallyTrue,
            difficulty_level: 3,
            category: ClaimCategory::Politics,
            xp_reward: 200,
        },
        LearningScenario {
            id: "scenario_7".to_string(),
            title: "Social Media Claims".to_string(),
            description: "Fact-checking viral social media content".to_string(),
            claim_text: "Eating carrots improves night vision significantly".to_string(),
            correct_verdict: VerdictCategory::Misleading,
            difficulty_level: 2,
            category: ClaimCategory::Health,
            xp_reward: 150,
        },
        LearningScenario {
            id: "scenario_8".to_string(),
            title: "Scientific Studies".to_string(),
            description: "Understanding and interpreting scientific research".to_string(),
            claim_text: "A single study proves that chocolate prevents heart disease".to_string(),
            correct_verdict: VerdictCategory::Misleading,
            difficulty_level: 3,
            category: ClaimCategory::Science,
            xp_reward: 200,
        },
    ];

    // Initialize static scenarios
    LEARNING_SCENARIOS.with(|scenarios_map| {
        for scenario in scenarios {
            scenarios_map.borrow_mut().insert(scenario.id.clone(), scenario);
        }
    });
    
    // Initialize scenario library
    SCENARIO_LIBRARY.with(|lib| {
        let mut library = lib.borrow_mut();
        library.static_scenarios = LEARNING_SCENARIOS.with(|scenarios_map| {
            scenarios_map.borrow().iter().map(|(_, scenario)| scenario).collect()
        });
    });
}

#[query]
fn get_scenario_library_stats() -> HashMap<String, u32> {
    let mut stats = HashMap::new();
    
    SCENARIO_LIBRARY.with(|lib| {
        let library = lib.borrow();
        stats.insert("static_scenarios".to_string(), library.static_scenarios.len() as u32);
        stats.insert("ai_generated_scenarios".to_string(), library.ai_generated_scenarios.len() as u32);
        
        // Category breakdown
        let mut category_counts = HashMap::new();
        for scenario in &library.static_scenarios {
            let category = format!("{:?}", scenario.category);
            *category_counts.entry(category).or_insert(0) += 1;
        }
        for scenario in &library.ai_generated_scenarios {
            let category = format!("{:?}", scenario.category);
            *category_counts.entry(category).or_insert(0) += 1;
        }
        
        for (category, count) in category_counts {
            stats.insert(format!("category_{}", category), count);
        }
    });
    
    stats
}

fn generate_scenario_id() -> String {
    format!("scenario_{}_{}", time(), ic_cdk::api::id())
}

#[derive(candid::CandidType, serde::Serialize, serde::Deserialize)]
struct LeaderboardEntry {
    user_id: String,
    total_xp: u32,
    level: u32,
    completed_scenarios: u32,
    best_streak: u32,
}
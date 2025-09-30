#[cfg(test)]
mod tests {
    use super::*;
    use candid::{Nat, Principal};
    use ic_cdk::api::time;
    use shared::{ClaimCategory, VerdictCategory};

    #[test]
    fn test_create_learning_scenario() {
        let scenario = create_learning_scenario(
            "Test Scenario".to_string(),
            "A test scenario for fact-checking".to_string(),
            "The sky is blue".to_string(),
            VerdictCategory::True,
            1,
            ClaimCategory::Science,
            100,
        );

        assert!(scenario.is_ok());
        let scenario = scenario.unwrap();
        assert_eq!(scenario.title, "Test Scenario");
        assert_eq!(scenario.difficulty_level, 1);
        assert_eq!(scenario.xp_reward, 100);
    }

    #[test]
    fn test_complete_scenario_correct() {
        // First create a scenario
        let scenario = create_learning_scenario(
            "Test Scenario".to_string(),
            "A test scenario".to_string(),
            "Water boils at 100°C".to_string(),
            VerdictCategory::True,
            1,
            ClaimCategory::Science,
            100,
        ).unwrap();

        // Complete the scenario with correct answer
        let result = complete_scenario(
            "user_123".to_string(),
            scenario.id.clone(),
            VerdictCategory::True,
        );

        assert!(result.is_ok());
        let result = result.unwrap();
        assert!(result.is_correct);
        assert_eq!(result.xp_earned, 100);
        assert_eq!(result.new_level, 1);
    }

    #[test]
    fn test_complete_scenario_incorrect() {
        // First create a scenario
        let scenario = create_learning_scenario(
            "Test Scenario".to_string(),
            "A test scenario".to_string(),
            "Water boils at 100°C".to_string(),
            VerdictCategory::True,
            1,
            ClaimCategory::Science,
            100,
        ).unwrap();

        // Complete the scenario with incorrect answer
        let result = complete_scenario(
            "user_123".to_string(),
            scenario.id.clone(),
            VerdictCategory::False,
        );

        assert!(result.is_ok());
        let result = result.unwrap();
        assert!(!result.is_correct);
        assert_eq!(result.xp_earned, 50); // Half XP for incorrect answer
        assert_eq!(result.current_streak, 0);
    }

    #[test]
    fn test_get_scenarios_by_category() {
        // Create scenarios in different categories
        create_learning_scenario(
            "Science Scenario".to_string(),
            "Science test".to_string(),
            "Test claim".to_string(),
            VerdictCategory::True,
            1,
            ClaimCategory::Science,
            100,
        ).unwrap();

        create_learning_scenario(
            "Health Scenario".to_string(),
            "Health test".to_string(),
            "Test claim".to_string(),
            VerdictCategory::True,
            1,
            ClaimCategory::Health,
            100,
        ).unwrap();

        let science_scenarios = get_scenarios_by_category(ClaimCategory::Science);
        let health_scenarios = get_scenarios_by_category(ClaimCategory::Health);

        assert_eq!(science_scenarios.len(), 1);
        assert_eq!(health_scenarios.len(), 1);
        assert_eq!(science_scenarios[0].title, "Science Scenario");
        assert_eq!(health_scenarios[0].title, "Health Scenario");
    }

    #[test]
    fn test_user_progress_tracking() {
        let user_id = "test_user".to_string();
        
        // Get initial progress
        let progress = get_user_progress(user_id.clone()).unwrap();
        assert_eq!(progress.total_xp, 0);
        assert_eq!(progress.level, 1);
        assert_eq!(progress.current_streak, 0);

        // Create and complete a scenario
        let scenario = create_learning_scenario(
            "Test Scenario".to_string(),
            "Test".to_string(),
            "Test claim".to_string(),
            VerdictCategory::True,
            1,
            ClaimCategory::Science,
            100,
        ).unwrap();

        let result = complete_scenario(
            user_id.clone(),
            scenario.id,
            VerdictCategory::True,
        ).unwrap();

        assert_eq!(result.xp_earned, 100);
        assert_eq!(result.current_streak, 1);

        // Check updated progress
        let updated_progress = get_user_progress(user_id).unwrap();
        assert_eq!(updated_progress.total_xp, 100);
        assert_eq!(updated_progress.current_streak, 1);
        assert_eq!(updated_progress.best_streak, 1);
    }

    #[test]
    fn test_leaderboard() {
        // Create multiple users with different XP
        complete_scenario(
            "user_1".to_string(),
            "scenario_1".to_string(),
            VerdictCategory::True,
        ).ok();

        complete_scenario(
            "user_2".to_string(),
            "scenario_1".to_string(),
            VerdictCategory::True,
        ).ok();

        let leaderboard = get_leaderboard(Some(10));
        assert!(leaderboard.len() >= 2);
        
        // Check that leaderboard is sorted by XP (descending)
        if leaderboard.len() >= 2 {
            assert!(leaderboard[0].total_xp >= leaderboard[1].total_xp);
        }
    }

    #[test]
    fn test_level_calculation() {
        // Test level calculation with different XP amounts
        assert_eq!(calculate_level(0), 1);
        assert_eq!(calculate_level(499), 1);
        assert_eq!(calculate_level(500), 2);
        assert_eq!(calculate_level(1200), 3);
        assert_eq!(calculate_level(16000), 10);
        assert_eq!(calculate_level(20000), 10); // Max level
    }

    #[test]
    fn test_milestone_checking() {
        let mut progress = UserProgress {
            user_id: "test_user".to_string(),
            total_xp: 0,
            level: 1,
            completed_scenarios: vec!["s1".to_string(), "s2".to_string(), "s3".to_string(), 
                                   "s4".to_string(), "s5".to_string(), "s6".to_string(),
                                   "s7".to_string(), "s8".to_string(), "s9".to_string(),
                                   "s10".to_string()],
            milestones_achieved: Vec::new(),
            current_streak: 5,
            best_streak: 5,
        };

        let milestones = check_milestones(&progress);
        assert!(milestones.contains(&"first_10_scenarios".to_string()));
        assert!(milestones.contains(&"streak_master".to_string()));

        progress.level = 5;
        let milestones = check_milestones(&progress);
        assert!(milestones.contains(&"level_5_reached".to_string()));
    }
}
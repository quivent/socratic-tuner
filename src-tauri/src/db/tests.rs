//! Database tests for schema migrations and query performance

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::super::models::{TurnData, AdapterParams};
    use tempfile::NamedTempFile;

    #[test]
    fn test_schema_migration() {
        let temp_file = NamedTempFile::new().unwrap();
        let db = Database::new(temp_file.path().to_str().unwrap()).unwrap();

        // Should be at current version
        let version = db.get_schema_version().unwrap();
        assert_eq!(version, 10);
    }

    #[test]
    fn test_indexes_created() {
        let temp_file = NamedTempFile::new().unwrap();
        let db = Database::new(temp_file.path().to_str().unwrap()).unwrap();

        // Query sqlite_master to verify indexes
        let count: i32 = db
            .conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name LIKE 'idx_%'",
                [],
                |row| row.get(0),
            )
            .unwrap();

        // Should have all performance indexes
        assert!(count >= 9, "Expected at least 9 indexes, found {}", count);
    }

    #[test]
    fn test_compound_index_usage() {
        let temp_file = NamedTempFile::new().unwrap();
        let db = Database::new(temp_file.path().to_str().unwrap()).unwrap();

        // Create test discourse
        let discourse = db.create_discourse("Test Discourse", None).unwrap();

        // Add test turns
        let signals = TurnSignals {
            turn_idx: 0,
            gaba_mean: 0.5,
            dopamine_peak: 0.8,
            ne_mean: 0.6,
            ach_peak: 0.7,
            glutamate_mean: 0.55,
            serotonin_score: 0.65,
            consolidation_weight: 0.75,
        };

        for i in 0..10 {
            let prompt = format!("Prompt {}", i);
            let response = format!("Response {}", i);
            let turn_data = TurnData {
                discourse_id: &discourse.id,
                turn_idx: i,
                user_prompt: &prompt,
                model_response: &response,
                signals: &signals,
                layer_distribution: "[]",
                delta: 0.5,
                mind_id: None,
                mind_name: None,
            };
            db.add_turn(&turn_data).unwrap();
        }

        // Verify turns are retrieved in order
        let turns = db.get_turns(&discourse.id).unwrap();
        assert_eq!(turns.len(), 10);

        for (i, turn) in turns.iter().enumerate() {
            assert_eq!(turn.turn_idx, i as i32);
        }
    }

    #[test]
    fn test_experiment_stats() {
        let temp_file = NamedTempFile::new().unwrap();
        let db = Database::new(temp_file.path().to_str().unwrap()).unwrap();

        // Create experiment
        let exp = db
            .create_experiment("Test Experiment", "Testing stats", "V7_EXP_TEST", "{}")
            .unwrap();

        // Create discourses
        let d1 = db.create_discourse("Discourse 1", Some(&exp.id)).unwrap();
        db.update_discourse(&d1.id, 5, 2.5, None, None).unwrap();

        let d2 = db.create_discourse("Discourse 2", Some(&exp.id)).unwrap();
        db.update_discourse(&d2.id, 3, 1.5, None, None).unwrap();

        // Get stats
        let stats = db.get_experiment_stats(&exp.id).unwrap();
        assert_eq!(stats.discourse_count, 2);
        assert_eq!(stats.total_turns, 8);
        assert_eq!(stats.total_delta, 4.0);
    }

    #[test]
    fn test_adapter_lineage() {
        let temp_file = NamedTempFile::new().unwrap();
        let db = Database::new(temp_file.path().to_str().unwrap()).unwrap();

        // Create parent adapter
        let parent_params = AdapterParams {
            name: "Parent Adapter",
            path: "/path/to/parent",
            discourse_id: None,
            parent_id: None,
            turn_count: 10,
            total_delta: 5.0,
            notes: None,
        };
        let parent = db.create_adapter(&parent_params).unwrap();

        // Create child adapters
        for i in 0..3 {
            let child_name = format!("Child {}", i);
            let child_path = format!("/path/to/child_{}", i);
            let child_params = AdapterParams {
                name: &child_name,
                path: &child_path,
                discourse_id: None,
                parent_id: Some(&parent.id),
                turn_count: 5,
                total_delta: 2.5,
                notes: None,
            };
            db.create_adapter(&child_params).unwrap();
        }

        // Query children using index
        let children = db.get_child_adapters(&parent.id).unwrap();
        assert_eq!(children.len(), 3);

        // Verify all children reference parent
        for child in children {
            assert_eq!(child.parent_id.as_ref().unwrap(), &parent.id);
        }
    }

    #[test]
    fn test_recent_turns() {
        let temp_file = NamedTempFile::new().unwrap();
        let db = Database::new(temp_file.path().to_str().unwrap()).unwrap();

        // Create multiple discourses with turns
        for d_idx in 0..3 {
            let discourse = db
                .create_discourse(&format!("Discourse {}", d_idx), None)
                .unwrap();

            let signals = TurnSignals {
                turn_idx: 0,
                gaba_mean: 0.5,
                dopamine_peak: 0.8,
                ne_mean: 0.6,
                ach_peak: 0.7,
                glutamate_mean: 0.55,
                serotonin_score: 0.65,
                consolidation_weight: 0.75,
            };

            for t_idx in 0..5 {
                let prompt = format!("Prompt {}-{}", d_idx, t_idx);
                let response = format!("Response {}-{}", d_idx, t_idx);
                let turn_data = TurnData {
                    discourse_id: &discourse.id,
                    turn_idx: t_idx,
                    user_prompt: &prompt,
                    model_response: &response,
                    signals: &signals,
                    layer_distribution: "[]",
                    delta: 0.5,
                    mind_id: None,
                    mind_name: None,
                };
                db.add_turn(&turn_data).unwrap();

                // Small delay to ensure different timestamps
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }

        // Get 10 most recent turns
        let recent = db.get_recent_turns(10).unwrap();
        assert_eq!(recent.len(), 10);

        // Verify chronological order (descending)
        for i in 1..recent.len() {
            assert!(recent[i - 1].created_at >= recent[i].created_at);
        }
    }

    #[test]
    fn test_optimize() {
        let temp_file = NamedTempFile::new().unwrap();
        let db = Database::new(temp_file.path().to_str().unwrap()).unwrap();

        // Add some data
        let discourse = db.create_discourse("Test", None).unwrap();
        let signals = TurnSignals {
            turn_idx: 0,
            gaba_mean: 0.5,
            dopamine_peak: 0.8,
            ne_mean: 0.6,
            ach_peak: 0.7,
            glutamate_mean: 0.55,
            serotonin_score: 0.65,
            consolidation_weight: 0.75,
        };

        for i in 0..100 {
            let turn_data = TurnData {
                discourse_id: &discourse.id,
                turn_idx: i,
                user_prompt: "Test prompt",
                model_response: "Test response",
                signals: &signals,
                layer_distribution: "[]",
                delta: 0.5,
                mind_id: None,
                mind_name: None,
            };
            db.add_turn(&turn_data).unwrap();
        }

        // Optimize should not error
        db.optimize().unwrap();
    }

    #[test]
    fn test_mind_tracking() {
        let temp_file = NamedTempFile::new().unwrap();
        let db = Database::new(temp_file.path().to_str().unwrap()).unwrap();

        // Create test discourse
        let discourse = db.create_discourse("Mind Test Discourse", None).unwrap();

        let signals = TurnSignals {
            turn_idx: 0,
            gaba_mean: 0.5,
            dopamine_peak: 0.8,
            ne_mean: 0.6,
            ach_peak: 0.7,
            glutamate_mean: 0.55,
            serotonin_score: 0.65,
            consolidation_weight: 0.75,
        };

        // Add turn with mind information
        let turn_data_with_mind = TurnData {
            discourse_id: &discourse.id,
            turn_idx: 0,
            user_prompt: "Test prompt with mind",
            model_response: "Test response",
            signals: &signals,
            layer_distribution: "[]",
            delta: 0.5,
            mind_id: Some("dave-ferrucci"),
            mind_name: Some("Dave Ferrucci"),
        };
        db.add_turn(&turn_data_with_mind).unwrap();

        // Add turn without mind information (backwards compatibility)
        let turn_data_no_mind = TurnData {
            discourse_id: &discourse.id,
            turn_idx: 1,
            user_prompt: "Test prompt without mind",
            model_response: "Test response",
            signals: &signals,
            layer_distribution: "[]",
            delta: 0.5,
            mind_id: None,
            mind_name: None,
        };
        db.add_turn(&turn_data_no_mind).unwrap();

        // Verify turns are retrieved with mind info
        let turns = db.get_turns(&discourse.id).unwrap();
        assert_eq!(turns.len(), 2);

        // First turn should have mind info
        assert_eq!(turns[0].mind_id.as_deref(), Some("dave-ferrucci"));
        assert_eq!(turns[0].mind_name.as_deref(), Some("Dave Ferrucci"));

        // Second turn should have no mind info
        assert!(turns[1].mind_id.is_none());
        assert!(turns[1].mind_name.is_none());

        // Test get_turns_by_mind
        let ferrucci_turns = db.get_turns_by_mind("dave-ferrucci").unwrap();
        assert_eq!(ferrucci_turns.len(), 1);
        assert_eq!(ferrucci_turns[0].mind_name.as_deref(), Some("Dave Ferrucci"));

        // Test get_active_minds
        let minds = db.get_active_minds().unwrap();
        assert_eq!(minds.len(), 1);
        assert_eq!(minds[0].0, "dave-ferrucci");
        assert_eq!(minds[0].1, "Dave Ferrucci");
    }

    #[test]
    fn test_mind_indexes() {
        let temp_file = NamedTempFile::new().unwrap();
        let db = Database::new(temp_file.path().to_str().unwrap()).unwrap();

        // Query sqlite_master to verify mind-related indexes
        let mind_index_count: i32 = db
            .conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name LIKE 'idx_turns_mind%'",
                [],
                |row| row.get(0),
            )
            .unwrap();

        // Should have mind-related indexes from v4 migration
        assert!(mind_index_count >= 2, "Expected at least 2 mind indexes, found {}", mind_index_count);
    }
}

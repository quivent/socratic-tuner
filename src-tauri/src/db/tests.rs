//! Database tests for schema migrations and query performance

#[cfg(test)]
mod tests {
    use super::super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_schema_migration() {
        let temp_file = NamedTempFile::new().unwrap();
        let db = Database::new(temp_file.path().to_str().unwrap()).unwrap();

        // Should be at current version
        let version = db.get_schema_version().unwrap();
        assert_eq!(version, 2);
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
            db.add_turn(
                &discourse.id,
                i,
                &format!("Prompt {}", i),
                &format!("Response {}", i),
                &signals,
                "[]",
                0.5,
            )
            .unwrap();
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
        let parent = db
            .create_adapter(
                "Parent Adapter",
                "/path/to/parent",
                None,
                None,
                10,
                5.0,
                None,
            )
            .unwrap();

        // Create child adapters
        for i in 0..3 {
            db.create_adapter(
                &format!("Child {}", i),
                &format!("/path/to/child_{}", i),
                None,
                Some(&parent.id),
                5,
                2.5,
                None,
            )
            .unwrap();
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
                db.add_turn(
                    &discourse.id,
                    t_idx,
                    &format!("Prompt {}-{}", d_idx, t_idx),
                    &format!("Response {}-{}", d_idx, t_idx),
                    &signals,
                    "[]",
                    0.5,
                )
                .unwrap();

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
            db.add_turn(
                &discourse.id,
                i,
                "Test prompt",
                "Test response",
                &signals,
                "[]",
                0.5,
            )
            .unwrap();
        }

        // Optimize should not error
        db.optimize().unwrap();
    }
}

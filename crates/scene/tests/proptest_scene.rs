// SPDX-License-Identifier: MIT
use fettle_geom::Vec3;
use fettle_scene::command::*;
use fettle_scene::engine::Engine;
use fettle_scene::model::Rgb;
use proptest::prelude::*;

#[derive(Clone, Debug)]
enum SmallOp {
    AddBox,
    Move([f64; 3]),
    Rotate(f64),
    Scale([f64; 3]),
    SetColor([u8; 3]),
    Duplicate,
    SelectLast,
    SelectAll,
    Delete,
    Group,
    BooleanMerge,
}

fn small_op() -> impl Strategy<Value = SmallOp> {
    prop_oneof![
        3 => Just(SmallOp::AddBox),
        3 => prop::array::uniform3(-5.0f64..5.0).prop_map(SmallOp::Move),
        2 => (-90.0f64..90.0).prop_map(SmallOp::Rotate),
        2 => prop::array::uniform3(0.5f64..2.0).prop_map(SmallOp::Scale),
        1 => prop::array::uniform3(0u8..=255).prop_map(SmallOp::SetColor),
        2 => Just(SmallOp::Duplicate),
        1 => Just(SmallOp::SelectLast),
        1 => Just(SmallOp::SelectAll),
        1 => Just(SmallOp::Delete),
        1 => Just(SmallOp::Group),
        1 => Just(SmallOp::BooleanMerge),
    ]
}

fn to_command(op: &SmallOp) -> Command {
    match op {
        SmallOp::AddBox => Command::Add {
            spec: PrimSpec::Box {
                size: [10.0, 10.0, 10.0],
            },
            name: None,
            at_mm: None,
        },
        SmallOp::Move(by) => Command::Move {
            by_mm: Vec3::new(by[0], by[1], by[2]),
            targets: None,
        },
        SmallOp::Rotate(deg) => Command::Rotate {
            rotation: RotateSpec::Axis {
                axis: Vec3::new(0.0, 0.0, 1.0),
                label: Some("z".to_string()),
            },
            degrees: *deg,
            targets: None,
        },
        SmallOp::Scale(s) => Command::Scale {
            factors: *s,
            targets: None,
        },
        SmallOp::SetColor(c) => Command::SetColor {
            color: Rgb(*c),
            targets: None,
        },
        SmallOp::Duplicate => Command::Duplicate { targets: None },
        SmallOp::SelectLast => Command::Select {
            targets: SelectSpec::Last,
        },
        SmallOp::SelectAll => Command::Select {
            targets: SelectSpec::All,
        },
        SmallOp::Delete => Command::Delete { targets: None },
        SmallOp::Group => Command::Group {
            targets: None,
            name: None,
        },
        SmallOp::BooleanMerge => Command::Boolean {
            op: BoolOpSpec::Merge,
            targets: None,
            name: None,
        },
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(36))]

    #[test]
    fn random_command_sequences_undo_redo_invariants(ops in prop::collection::vec(small_op(), 1..14)) {
        let mut engine = Engine::new();
        let initial = engine.scene.digest();
        // Baseline object so the first selection exists.
        engine.execute(&to_command(&SmallOp::AddBox)).expect("baseline add");
        let base_after_add = engine.scene.digest();

        let mut checkpoints = vec![initial.clone(), base_after_add];
        let mut successes = 1usize; // baseline add is a successful undoable command
        for op in &ops {
            if engine.execute(&to_command(op)).is_ok() {
                successes += 1;
                checkpoints.push(engine.scene.digest());
            }
        }
        let final_digest = engine.scene.digest();
        prop_assert_eq!(&final_digest, checkpoints.last().unwrap());
        let n = successes;
        prop_assert_eq!(n, engine.undo_depth());

        // Undo all the way to the initial empty scene.
        for _ in 0..n {
            let out = engine.execute(&Command::Undo).unwrap();
            prop_assert!(out.result.starts_with("Undo: "));
        }
        prop_assert_eq!(&engine.scene.digest(), &initial);
        prop_assert_eq!(engine.undo_depth(), 0);
        prop_assert_eq!(engine.redo_depth(), n);
        let out = engine.execute(&Command::Undo).unwrap();
        prop_assert_eq!(out.result, "Nothing to undo.");
        prop_assert_eq!(&engine.scene.digest(), &initial);

        // Redo all the way forward.
        for _ in 0..n {
            let out = engine.execute(&Command::Redo).unwrap();
            prop_assert!(out.result.starts_with("Redo: "));
        }
        prop_assert_eq!(&engine.scene.digest(), &final_digest);
        prop_assert_eq!(engine.undo_depth(), n);
        prop_assert_eq!(engine.redo_depth(), 0);
        let out = engine.execute(&Command::Redo).unwrap();
        prop_assert_eq!(out.result, "Nothing to redo.");
        prop_assert_eq!(&engine.scene.digest(), &final_digest);

        // Partial undo k matches the checkpoint after n-k successful commands.
        let k = (n / 2).max(1).min(n);
        for _ in 0..k {
            engine.execute(&Command::Undo).unwrap();
        }
        prop_assert_eq!(&engine.scene.digest(), &checkpoints[n - k]);
        for _ in 0..k {
            engine.execute(&Command::Redo).unwrap();
        }
        prop_assert_eq!(&engine.scene.digest(), &final_digest);

        // A new undoable command after undo clears redo.
        engine.execute(&Command::Undo).unwrap();
        prop_assert!(engine.redo_depth() >= 1);
        engine.execute(&to_command(&SmallOp::AddBox)).unwrap();
        prop_assert_eq!(engine.redo_depth(), 0);
        let _ = &mut engine;
    }

    #[test]
    fn failing_commands_are_transactional(
        by in prop::array::uniform3(-20.0f64..20.0),
    ) {
        let mut engine = Engine::new();
        engine.execute(&to_command(&SmallOp::AddBox)).unwrap();
        let before = engine.scene.digest();
        let undo_before = engine.undo_depth();
        // Unknown reference fails and must leave scene + stacks untouched.
        let err = engine.execute(&Command::Move {
            by_mm: Vec3::new(by[0], by[1], by[2]),
            targets: Some(vec!["No Such Object".to_string()]),
        });
        prop_assert!(err.is_err());
        prop_assert_eq!(&engine.scene.digest(), &before);
        prop_assert_eq!(engine.undo_depth(), undo_before);
        // Boolean with a single operand fails cleanly.
        let err = engine.execute(&Command::Boolean {
            op: BoolOpSpec::Subtract,
            targets: None,
            name: None,
        });
        prop_assert!(err.is_err());
        prop_assert_eq!(&engine.scene.digest(), &before);
        prop_assert_eq!(engine.undo_depth(), undo_before);
    }
}

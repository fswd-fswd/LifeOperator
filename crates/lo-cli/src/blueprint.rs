//! Re-exports `.lo` language execution, `.lo` inspection, and organ-freezing primitives from `lo-lang`.

pub use lo_lang::{
    execute_blueprint_file, execute_blueprint_str, execute_lo_path, execute_session_file,
    execute_session_with_space, freeze_lo_unit, inspect_lo_target, BlueprintRunReport,
    LoExecutionOutcome, SessionRunReport, SpaceSession, UnitMountReport,
};

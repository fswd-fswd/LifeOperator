pub mod blueprint;
pub mod package;

use std::path::Path;

pub use blueprint::{execute_blueprint_file, execute_blueprint_str, BlueprintRunReport};
pub use package::{execute_session_file, SessionRunReport, SpaceSession, UnitMountReport};
use serde::{Deserialize, Serialize};

use crate::blueprint::tokenize;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum LoExecutionOutcome {
    Blueprint(BlueprintRunReport),
    UnitPackage(UnitMountReport),
    Session(SessionRunReport),
}

/// Auto-detects and executes any `.lo` file or package directory:
/// - directory -> executes `<dir>/session.lo`
/// - `session <name> { ... }` -> multi-package dynamic encounter & late-mount session
/// - `unit <name> { ... }` -> mounts & validates a standalone modular `Unit` package
/// - `space <name> { ... }` -> executes a declarative `Space` commitment blueprint
pub fn execute_lo_path(path: &Path) -> Result<LoExecutionOutcome, String> {
    if path.is_dir() {
        return execute_session_file(path).map(LoExecutionOutcome::Session);
    }
    let src = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read `{}`: {e}", path.display()))?;
    let toks = tokenize(&src)?;
    let first = toks.first().ok_or("empty .lo file")?;
    match first {
        blueprint::Tok::Ident(kw) if kw == "session" => {
            execute_session_file(path).map(LoExecutionOutcome::Session)
        }
        blueprint::Tok::Ident(kw) if kw == "unit" => {
            let mut sess = SpaceSession::new("unit_verify");
            sess.mount_unit_str(&src, Some(path.display().to_string()))
                .map(LoExecutionOutcome::UnitPackage)
        }
        blueprint::Tok::Ident(kw) if kw == "space" => {
            execute_blueprint_str(&src).map(LoExecutionOutcome::Blueprint)
        }
        other => Err(format!(
            "expected `.lo` file to begin with `unit`, `session`, or `space`, got {other:?}"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_blueprint_ambient_gain_and_above_2_pow_53_preserved() {
        let src = r#"
        space exact_large_stride {
          cell seq : Int = [9007199254740993, 9007199254740993, 9007199254740993]
          cell next_val : Int = 0

          promise arithmetic_progression(tolerance = 1e-9) {
            seq[-2] - 2 * seq[-1] + seq == 0
            seq == 9007199254740993
          }

          operator extrapolate -> next_val {
            2 * seq - seq[-1]
          }

          discover_ports stride(threshold = 1e-6)
          steer stride_0 by root delta = 0
          assert_exact_int(seq[-2], 9007199254740993)
          steer stride_0 by root delta = 3
          assert_exact_int(seq[-2], 9007199254740999)
          assert_exact_int(seq[-1], 9007199254740996)
          assert_exact_int(seq, 9007199254740993)
        }
        "#;
        let rep = execute_blueprint_str(src).unwrap();
        assert_eq!(rep.emergent_ports_born, vec!["stride_0"]);
        assert_eq!(rep.assertions_passed, 4);
    }
}

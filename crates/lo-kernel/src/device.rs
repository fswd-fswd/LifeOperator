use std::collections::BTreeMap;

use lo_core::{LoError, SideEffectClass, Value};

/// Host-independent boundary port separating the living kernel from external files,
/// tools, physical actuators, or network services.
pub trait BoundaryDevice: Send + Sync {
    fn name(&self) -> &str;
    fn side_effect_class(&self) -> SideEffectClass;

    /// Maps a command to an equivalence-class ID of observable external consequences
    /// so synonymous command aliases do not trigger false conflict hesitation.
    fn consequence_id(&self, _command: &Value) -> u32 {
        0
    }

    /// Creates an isolated in-memory replica for counterfactual probing inside `ShadowSpace`.
    /// Purely irreversible physical effectors without safe simulation return `None`.
    fn fork_shadow(&self) -> Option<Box<dyn BoundaryDevice>> {
        None
    }

    fn execute(&mut self, command: &Value) -> Result<Value, LoError>;
}

/// Deterministic 64-bit exact arithmetic & register peripheral accessible across the boundary
/// without polluting continuous/plastic internal representations.
#[derive(Clone, Debug, Default)]
pub struct ExactRegisterDevice {
    device_name: String,
    registers: BTreeMap<String, i64>,
}

impl ExactRegisterDevice {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            device_name: name.into(),
            registers: BTreeMap::new(),
        }
    }
}

impl BoundaryDevice for ExactRegisterDevice {
    fn name(&self) -> &str {
        &self.device_name
    }

    fn side_effect_class(&self) -> SideEffectClass {
        SideEffectClass::Shadowable
    }

    fn fork_shadow(&self) -> Option<Box<dyn BoundaryDevice>> {
        Some(Box::new(self.clone()))
    }

    fn execute(&mut self, command: &Value) -> Result<Value, LoError> {
        let verb = command
            .get_pointer("/verb")
            .and_then(|v| v.as_str())
            .ok_or_else(|| LoError::DeviceError("missing /verb in register command".into()))?;

        match verb {
            "add64" => {
                let a = command
                    .get_pointer("/a")
                    .and_then(|v| v.as_exact_int())
                    .ok_or_else(|| LoError::TypeError("add64 requires ExactInt /a".into()))?;
                let b = command
                    .get_pointer("/b")
                    .and_then(|v| v.as_exact_int())
                    .ok_or_else(|| LoError::TypeError("add64 requires ExactInt /b".into()))?;
                let sum = (a as i128) + (b as i128);
                let out = i64::try_from(sum)
                    .map_err(|_| LoError::DeviceError("i64 overflow in add64".into()))?;
                Ok(Value::ExactInt(out))
            }
            "sub64" => {
                let a = command
                    .get_pointer("/a")
                    .and_then(|v| v.as_exact_int())
                    .ok_or_else(|| LoError::TypeError("sub64 requires ExactInt /a".into()))?;
                let b = command
                    .get_pointer("/b")
                    .and_then(|v| v.as_exact_int())
                    .ok_or_else(|| LoError::TypeError("sub64 requires ExactInt /b".into()))?;
                let diff = (a as i128) - (b as i128);
                let out = i64::try_from(diff)
                    .map_err(|_| LoError::DeviceError("i64 overflow in sub64".into()))?;
                Ok(Value::ExactInt(out))
            }
            "store" => {
                let slot = command
                    .get_pointer("/slot")
                    .and_then(|v| v.as_str())
                    .unwrap_or("acc")
                    .to_string();
                let val = command
                    .get_pointer("/val")
                    .and_then(|v| v.as_exact_int())
                    .ok_or_else(|| LoError::TypeError("store requires ExactInt /val".into()))?;
                self.registers.insert(slot, val);
                Ok(Value::ExactInt(val))
            }
            "load" => {
                let slot = command
                    .get_pointer("/slot")
                    .and_then(|v| v.as_str())
                    .unwrap_or("acc");
                Ok(self
                    .registers
                    .get(slot)
                    .copied()
                    .map(Value::ExactInt)
                    .unwrap_or(Value::Unbound))
            }
            other => Err(LoError::DeviceError(format!(
                "unknown ExactRegisterDevice verb: {other}"
            ))),
        }
    }
}

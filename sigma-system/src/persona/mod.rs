//! Persona Management Module
//! Inspired by SigmaOS Linux and SigmaOS
//! Enables sovereign desktop personas and overlay environments.

/// SystemPersona represents a desktop environment persona/sovereign.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemPersona {
    SovereignSigmaOS,
    SigmaOSClassic,
    SigmaOSMinimal,
}

impl SystemPersona {
    pub fn label(&self) -> &'static str {
        match self {
            Self::SovereignSigmaOS => "SigmaOS Sovereign",
            Self::SigmaOSClassic => "SigmaOS Classic",
            Self::SigmaOSMinimal => "SigmaOS Minimal",
        }
    }
}

/// PersonaManager manages desktop persona selection and switching.
pub struct PersonaManager {
    current: SystemPersona,
}

impl Default for PersonaManager {
    fn default() -> Self {
        Self {
            current: SystemPersona::SovereignSigmaOS,
        }
    }
}

impl PersonaManager {
    pub fn new(initial: SystemPersona) -> Self {
        Self { current: initial }
    }

    pub fn current(&self) -> SystemPersona {
        self.current
    }

    pub fn switch_persona(&mut self, next: SystemPersona) {
        self.current = next;
    }
}
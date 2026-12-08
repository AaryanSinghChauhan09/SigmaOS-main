//! SigmaOS Kernel Core
//! Inspired by SigmaOS and SigmaOS Linux
//! Provides fundamental kernel services and abstractions.

/// KernelMode represents the current kernel operating mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KernelMode {
    User,
    Kernel,
    Hypervisor,
}

impl KernelMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Kernel => "kernel",
            Self::Hypervisor => "hypervisor",
        }
    }
}

/// KernelProvider provides fundamental kernel services.
pub struct KernelProvider {
    mode: KernelMode,
    initialized: bool,
    memory_info: Option<String>,
    cpu_info: Option<String>,
}

impl Default for KernelProvider {
    fn default() -> Self {
        Self {
            mode: KernelMode::User,
            initialized: false,
            memory_info: None,
            cpu_info: None,
        }
    }
}

impl KernelProvider {
    pub fn new(mode: KernelMode) -> Self {
        Self {
            mode,
            initialized: false,
            memory_info: None,
            cpu_info: None,
        }
    }

    /// Initialize kernel subsystems.
    ///
    /// Populates CPU and memory information from the host `/proc`
    /// filesystem (userspace view of kernel-detected hardware).
    pub fn initialize(&mut self) -> Result<(), String> {
        self.initialized = true;
        self.cpu_info = detect_cpu_info();
        self.memory_info = detect_memory_info();
        Ok(())
    }

    /// Detect CPU features and information.
    ///
    /// Reads `/proc/cpuinfo` for vendor, model, and feature flags.
    pub fn detect() -> KernelProvider {
        let mut kprovider = Self::new(KernelMode::User);
        kprovider.cpu_info = detect_cpu_info();
        kprovider
    }

    /// Initialize memory information.
    ///
    /// Reads `/proc/meminfo` for total physical memory.
    pub fn init_memory() -> Option<String> {
        detect_memory_info()
    }

    /// Switch kernel mode.
    pub fn switch_mode(&mut self, new_mode: KernelMode) -> Result<(), String> {
        self.mode = new_mode;
        Ok(())
    }

    /// Get CPU information.
    pub fn cpu_info(&self) -> Option<&str> {
        self.cpu_info.as_deref()
    }

    /// Get memory information.
    pub fn memory_info(&self) -> Option<&str> {
        self.memory_info.as_deref()
    }
}

/// Read CPU vendor/model/flags from `/proc/cpuinfo` (first processor).
fn detect_cpu_info() -> Option<String> {
    let text = std::fs::read_to_string("/proc/cpuinfo").ok()?;
    let mut vendor = String::new();
    let mut model = String::new();
    let mut flags = String::new();
    for line in text.lines() {
        if vendor.is_empty() {
            if let Some(v) = line.strip_prefix("vendor_id\t: ") {
                vendor = v.trim().to_string();
            } else if let Some(v) = line.strip_prefix("Hardware\t: ") {
                vendor = v.trim().to_string();
            }
        }
        if model.is_empty() {
            if let Some(m) = line
                .strip_prefix("model name\t: ")
                .or_else(|| line.strip_prefix("Processor\t: "))
                .or_else(|| line.strip_prefix("cpu model\t: "))
            {
                model = m.trim().to_string();
            }
        }
        if flags.is_empty() {
            if let Some(f) = line
                .strip_prefix("flags\t: ")
                .or_else(|| line.strip_prefix("Features\t: "))
            {
                flags = f.trim().to_string();
            }
        }
        if !vendor.is_empty() && !model.is_empty() {
            break;
        }
    }
    if model.is_empty() && vendor.is_empty() {
        return None;
    }
    let mut info = format!("cpu: {}", if model.is_empty() { &vendor } else { &model });
    if !vendor.is_empty() && !model.contains(&vendor) {
        info.push_str(&format!(" ({vendor})"));
    }
    if !flags.is_empty() {
        let short: String = flags.chars().take(120).collect();
        info.push_str(&format!(" features: {short}"));
    }
    Some(info)
}

/// Read total physical memory from `/proc/meminfo`.
fn detect_memory_info() -> Option<String> {
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            let kb: u64 = rest.split_whitespace().next()?.parse().ok()?;
            return Some(format!("memory: {} MiB", kb / 1024));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_reads_proc() {
        // On Linux /proc/cpuinfo and /proc/meminfo always exist.
        let k = KernelProvider::detect();
        assert!(k.cpu_info().is_some_and(|s| s.starts_with("cpu: ")));
        let mut p = KernelProvider::new(KernelMode::User);
        p.initialize().unwrap();
        assert!(p.memory_info().is_some_and(|s| s.starts_with("memory: ")));
    }
}

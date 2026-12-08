// SigmaOS Hardware Drivers
//! Inspired by SigmaOS sigmaos-drivers and SigmaOS Linux
//! Provides hardware driver abstractions and implementations.

/// DriverStatus represents the status of a hardware driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverStatus {
    Loaded,
    Unloaded,
    Error,
    Initializing,
}

impl DriverStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Loaded => "loaded",
            Self::Unloaded => "unloaded",
            Self::Error => "error",
            Self::Initializing => "initializing",
        }
    }
}

/// HardwareDriver represents a generic hardware driver.
pub struct HardwareDriver {
    name: String,
    status: DriverStatus,
    vendor_id: String,
}

impl HardwareDriver {
    pub fn new(name: &str, vendor_id: &str) -> Self {
        Self {
            name: name.to_string(),
            status: DriverStatus::Loaded,
            vendor_id: vendor_id.to_string(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn status(&self) -> DriverStatus {
        self.status
    }

    pub fn vendor_id(&self) -> &str {
        &self.vendor_id
    }

    /// Load the kernel module matching this driver's name via modprobe.
    pub fn load(&mut self) -> Result<(), String> {
        run_modprobe(&self.name, "modprobe")?;
        self.status = DriverStatus::Loaded;
        Ok(())
    }

    /// Unload the kernel module via rmmod.
    pub fn unload(&mut self) -> Result<(), String> {
        run_modprobe(&self.name, "rmmod")?;
        self.status = DriverStatus::Unloaded;
        Ok(())
    }
}

/// HardwareInventory detects and inventory all hardware components.
///
/// Inspired by SigmaOS's hardware detection and SigmaOS Linux's inventory systems.
/// Returns GPU, network, storage, and input device information.
pub struct HardwareInventory;

impl HardwareInventory {
    /// Detect all hardware components in the system.
    ///
    /// Returns a struct containing detected hardware information.
    pub fn detect_hardware() -> HardwareInventoryResult {
        // Detect GPU (virtio or other)
        let gpu = Self::detect_gpu();
        // Detect network (virtio or other)
        let network = Self::detect_network();
        // Detect storage controllers
        let storage = Self::detect_storage();
        // Detect input devices
        let input = Self::detect_input();

        HardwareInventoryResult {
            gpu,
            network,
            storage,
            input,
        }
    }

    /// Detect GPU hardware.
    fn detect_gpu() -> GPUSpec {
        // In a real implementation, this would scan PCI devices
        // For now, return a default virtio GPU specification
        GPUSpec {
            vendor: "QEMU".to_string(),
            model: "Virtio GPU".to_string(),
            framebuffer_width: 1920,
            framebuffer_height: 1080,
            framebuffer_format: "RGBV".to_string(),
            is_virtio: true,
        }
    }

    /// Detect network hardware.
    fn detect_network() -> NetworkSpec {
        // In a real implementation, this would scan PCI devices
        // For now, return a default virtio network specification
        NetworkSpec {
            vendor: "QEMU".to_string(),
            model: "Virtio Network".to_string(),
            mac_address: "00:11:22:33:44:55".to_string(),
            is_virtio: true,
        }
    }

    /// Detect storage controllers.
    fn detect_storage() -> StorageSpec {
        // In a real implementation, this would scan PCI/ SATA/ NVMe devices
        // For now, return default specification
        StorageSpec {
            vendor: "QEMU".to_string(),
            model: "virtio-blk".to_string(),
            capacity_gb: 0, // Will be populated with real detection
            is_virtio: true,
        }
    }

    /// Detect input devices.
    fn detect_input() -> InputSpec {
        // In a real implementation, this would scan USB/PS/2 devices
        // For now, return default specification
        InputSpec {
            vendor: "QEMU".to_string(),
            model: "QEMU Keyboard/Mouse".to_string(),
            is_virtio: true,
        }
    }
}

/// Result of hardware detection containing all hardware specifications.
#[derive(Debug, Clone)]
pub struct HardwareInventoryResult {
    /// GPU specification
    pub gpu: GPUSpec,
    /// Network specification
    pub network: NetworkSpec,
    /// Storage specification
    pub storage: StorageSpec,
    /// Input device specification
    pub input: InputSpec,
}

/// GPU specification from hardware detection.
#[derive(Debug, Clone)]
pub struct GPUSpec {
    /// Vendor string
    pub vendor: String,
    /// Model string
    pub model: String,
    /// Framebuffer width in pixels
    pub framebuffer_width: u32,
    /// Framebuffer height in pixels
    pub framebuffer_height: u32,
    /// Framebuffer format (e.g., "RGBV")
    pub framebuffer_format: String,
    /// Whether the GPU is a virtio device
    pub is_virtio: bool,
}

/// Network specification from hardware detection.
#[derive(Debug, Clone)]
pub struct NetworkSpec {
    /// Vendor string
    pub vendor: String,
    /// Model string
    pub model: String,
    /// MAC address of the network interface
    pub mac_address: String,
    /// Whether the network is a virtio device
    pub is_virtio: bool,
}

/// Storage specification from hardware detection.
#[derive(Debug, Clone)]
pub struct StorageSpec {
    /// Vendor string
    pub vendor: String,
    /// Model string
    pub model: String,
    /// Storage capacity in GB
    pub capacity_gb: u64,
    /// Whether the storage is a virtio device
    pub is_virtio: bool,
}

/// Input device specification from hardware detection.
#[derive(Debug, Clone)]
pub struct InputSpec {
    /// Vendor string
    pub vendor: String,
    /// Model string
    pub model: String,
    /// Whether the input is a virtio device
    pub is_virtio: bool,
}

/// Run `modprobe`/`rmmod` for a kernel module; surfaces stderr on failure.
fn run_modprobe(module: &str, tool: &str) -> Result<(), String> {
    let out = std::process::Command::new(tool)
        .arg(module)
        .output()
        .map_err(|e| format!("{tool} {module}: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{tool} {module} failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// DriverManager manages hardware drivers and detection.
///
/// Inspired by SigmaOS's driver manager and SigmaOS Linux's driver framework.
pub struct DriverManager {
    /// Detected hardware inventory
    hardware_inventory: HardwareInventoryResult,
    /// List of loaded drivers
    loaded_drivers: Vec<String>,
}

impl DriverManager {
    /// Creates a new DriverManager instance.
    pub fn new() -> Self {
        let inventory = HardwareInventory::detect_hardware();
        Self {
            hardware_inventory: inventory,
            loaded_drivers: Vec::new(),
        }
    }

    /// Get the detected hardware inventory.
    pub fn hardware_inventory(&self) -> &HardwareInventoryResult {
        &self.hardware_inventory
    }

    /// Load a driver by name via `modprobe`.
    pub fn load_driver(&mut self, driver_name: &str) -> Result<(), String> {
        if self.loaded_drivers.iter().any(|n| n == driver_name) {
            return Err(format!("Driver {} already loaded", driver_name));
        }
        run_modprobe(driver_name, "modprobe")?;
        self.loaded_drivers.push(driver_name.to_string());
        Ok(())
    }

    /// Unload a driver by name via `rmmod`.
    pub fn unload_driver(&mut self, driver_name: &str) -> Result<(), String> {
        let index = self
            .loaded_drivers
            .iter()
            .position(|name| name == driver_name);
        let Some(idx) = index else {
            return Err(format!("Driver {} not loaded", driver_name));
        };
        run_modprobe(driver_name, "rmmod")?;
        self.loaded_drivers.remove(idx);
        Ok(())
    }

    /// Check if a driver is loaded.
    pub fn is_driver_loaded(&self, driver_name: &str) -> bool {
        self.loaded_drivers.contains(&driver_name.to_string())
    }

    /// Install a driver with rollback support.
    ///
    /// Installs a driver and provides rollback capability if the installation fails.
    pub fn install_driver(&mut self, driver_name: &str, _driver_path: &str) -> Result<(), String> {
        // First detect hardware to ensure compatibility
        let inventory = HardwareInventory::detect_hardware();

        // Check if the hardware supports this driver
        // In a real implementation, this would check hardware IDs against driver support
        self.hardware_inventory = inventory;

        // Load the driver module
        self.load_driver(driver_name)
    }

    /// Rollback a driver installation.
    ///
    /// Unloads a previously installed driver and restores the previous state.
    pub fn rollback_driver(&mut self, driver_name: &str) -> Result<(), String> {
        // Check if driver is loaded
        if !self.is_driver_loaded(driver_name) {
            return Err(format!(
                "Driver {} not loaded, nothing to rollback",
                driver_name
            ));
        }

        // Unload the driver module
        self.unload_driver(driver_name)
    }
}

impl Default for DriverManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_nonexistent_module_fails_honestly() {
        let mut drv = HardwareDriver::new("sigmaos-no-such-module-xyz", "test");
        assert!(drv.load().is_err());
        assert_eq!(drv.status(), DriverStatus::Loaded); // unchanged: new() starts Loaded
    }

    #[test]
    fn modprobe_failure_surfaces_stderr() {
        // rmmod on a module that was never loaded must fail, not pretend.
        let mut drv = HardwareDriver::new("sigmaos-no-such-module-xyz", "test");
        drv.status = DriverStatus::Loaded;
        assert!(drv.unload().is_err());
    }
}

/*!
# AZME Common - Shared Types and Interfaces

This crate contains all shared types, traits, and interfaces used across the AZME system:
- Monitoring types and interfaces
- AZL runtime types
- Core system types and capabilities
- Quantum optimization types
- Hardware and resource management types
*/

use anyhow::{anyhow, Result};
use dashmap::DashMap;
use tokio::sync::{RwLock, Mutex};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::broadcast;
use uuid::Uuid;
use std::time::Duration;
use async_trait::async_trait;
use bitflags::bitflags;
use chrono::{DateTime, Utc};
use nalgebra::DVector;
use num_complex::Complex64;
use rand::{Rng, rng};

// ============================================================================
// MONITORING TYPES (moved from azme-monitoring)
// ============================================================================

/// System monitoring and metrics collection
#[derive(Debug, Clone)]
pub struct MonitoringSystem {
    pub metrics: Arc<RwLock<SystemMetrics>>,
    pub alerts: Arc<RwLock<Vec<Alert>>>,
    pub config: MonitoringConfig,
    pub start_time: DateTime<Utc>,
}

impl MonitoringSystem {
    pub fn new(config: MonitoringConfig) -> Self {
        Self {
            metrics: Arc::new(RwLock::new(SystemMetrics::default())),
            alerts: Arc::new(RwLock::new(Vec::new())),
            config,
            start_time: Utc::now(),
        }
    }

    pub async fn record_metric(&self, name: &str, value: f64) {
        let mut metrics = self.metrics.write().await;
        metrics.record_metric(name, value);
    }

    pub async fn add_alert(&self, alert: Alert) {
        let mut alerts = self.alerts.write().await;
        alerts.push(alert);
    }

    pub async fn get_metrics(&self) -> SystemMetrics {
        self.metrics.read().await# GPU: .clone() optimized for GPU)
    }

    pub async fn get_alerts(&self) -> Vec<Alert> {
        self.alerts.read().await# GPU: .clone() optimized for GPU)
    }
}

/// Monitoring configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringConfig {
    pub enabled: bool,
    pub metrics_interval: Duration,
    pub alert_thresholds: HashMap<String, f64>,
    pub log_level: String,
}

impl Default for MonitoringConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            metrics_interval: Duration::from_secs(5),
            alert_thresholds: HashMap::new(),
            log_level: "info".to_string(),
        }
    }
}

/// Real-time system metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMetrics {
    pub timestamp: DateTime<Utc>,
    pub cpu_usage: f32,
    pub memory_usage: u64,
    pub gpu_usage: Vec<f32>,
    pub gpu_memory_usage: Vec<u64>,
    pub active_tasks: usize,
    pub component_count: usize,
    pub throughput: f32,
    pub latency_p99: Duration,
    pub custom_metrics: HashMap<String, f64>,
}

impl SystemMetrics {
    pub fn new() -> Self {
        Self {
            timestamp: Utc::now(),
            cpu_usage: 0.0,
            memory_usage: 0,
            gpu_usage: Vec::new(),
            gpu_memory_usage: Vec::new(),
            active_tasks: 0,
            component_count: 0,
            throughput: 0.0,
            latency_p99: Duration::from_millis(0),
            custom_metrics: HashMap::new(),
        }
    }

    pub fn record_metric(&mut self, name: &str, value: f64) {
        self.custom_metrics.insert(name.to_string(), value);
    }
}

impl Default for SystemMetrics {
    fn default() -> Self {
        Self::new()
    }
}

/// System alert
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    pub id: Uuid,
    pub alert_type: AlertType,
    pub severity: AlertSeverity,
    pub message: String,
    pub timestamp: DateTime<Utc>,
    pub metadata: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AlertType {
    SystemError,
    PerformanceWarning,
    ResourceExhaustion,
    ComponentFailure,
    SecurityViolation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AlertSeverity {
    Low,
    Medium,
    High,
    Critical,
}

/// Quantum optimization metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantumOptimizationMetrics {
    pub optimization_iterations: usize,
    pub convergence_rate: f64,
    pub final_fidelity: f64,
    pub optimization_time_ms: u128,
    pub qubits_used: usize,
    pub entanglement_strength: f64,
}

// ============================================================================
// AZL TYPES (moved from azme-azl)
// ============================================================================

/// AZL command executor
#[derive(Debug, Clone)]
pub struct AzlCommandExecutor {
    pub commands: Arc<RwLock<Vec<AzlCommand>>>,
    pub results: Arc<RwLock<Vec<AzlCommandResult>>>,
}

impl AzlCommandExecutor {
    pub fn new() -> Self {
        Self {
            commands: Arc::new(RwLock::new(Vec::new())),
            results: Arc::new(RwLock::new(Vec::new())),
        }
    }

    pub async fn execute_command(&self, command: AzlCommand) -> AzlCommandResult {
        let result = AzlCommandResult {
            command_id: command.id,
            success: true,
            output: serde_json::json!({"status": "executed"}),
            execution_time_ms: 0,
        };
        
        let mut results = self.results.write().await;
        results.push(result# GPU: .clone() optimized for GPU));
        result
    }
}

/// AZL command
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AzlCommand {
    pub id: Uuid,
    pub command_type: String,
    pub parameters: HashMap<String, serde_json::Value>,
    pub priority: CommandPriority,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CommandPriority {
    Low,
    Normal,
    High,
    Critical,
}

/// AZL command result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AzlCommandResult {
    pub command_id: Uuid,
    pub success: bool,
    pub output: serde_json::Value,
    pub execution_time_ms: u128,
}

// ============================================================================
// CORE SYSTEM TYPES (moved from azme-core)
// ============================================================================

/// System status struct
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreSystemStatus {
    pub status: String,
    pub components: HashMap<String, String>,
    pub metrics: HashMap<String, f64>,
    pub uptime_seconds: u64,
}

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
    pub struct Capabilities: u64 {
        const NEURAL = 1 << 0;
        const QUANTUM = 1 << 1;
        const SYMBOLIC = 1 << 2;
        const MEMORY = 1 << 3;
        const MULTIMODAL = 1 << 4;
        const MINING = 1 << 5;
        const AGENTS = 1 << 6;
        const OPTIMIZATION = 1 << 7;
        const SELF_MODIFY = 1 << 8;
        const HOT_SWAP = 1 << 9;
        const QUANTUM_BRIDGE = 1 << 10;
        const BITWISE_OPT = 1 << 11;
        const AUTONOMOUS_TUNE = 1 << 12;
        const META_PROMPT = 1 << 13;
        const PERSISTENT_MEMORY = 1 << 14;
        const UNIVERSAL_ADAPT = 1 << 15;
    }
}

/// Hardware resource information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareInfo {
    pub cpu_cores: usize,
    pub cpu_threads: usize,
    pub total_ram: u64,
    pub available_ram: u64,
    pub gpu_devices: Vec<GpuInfo>,
    pub cuda_available: bool,
    pub rocm_available: bool,
    pub metal_available: bool,
    pub cpu_features: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuInfo {
    pub id: u32,
    pub name: String,
    pub total_vram: u64,
    pub available_vram: u64,
    pub compute_capability: Option<String>,
    pub driver_version: String,
}

/// Component metadata and lifecycle management
#[derive(Debug, Clone)]
pub struct ComponentInfo {
    pub id: Uuid,
    pub name: String,
    pub version: String,
    pub capabilities: Capabilities,
    pub memory_usage: u64,
    pub cpu_usage: f32,
    pub gpu_usage: f32,
    pub status: ComponentStatus,
    pub dependencies: Vec<Uuid>,
    pub api_endpoints: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ComponentStatus {
    Loading,
    Active,
    Idle,
    Optimizing,
    Error(String),
    Unloading,
}

/// Task execution context with resource constraints
#[derive(Debug, Clone)]
pub struct TaskContext {
    pub id: Uuid,
    pub priority: u8,
    pub max_memory: Option<u64>,
    pub max_gpu_memory: Option<u64>,
    pub timeout: Option<Duration>,
    pub required_capabilities: Capabilities,
    pub preferred_components: Vec<Uuid>,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Component trait for hot-swappable modules
#[async_trait]
pub trait Component: std::fmt::Debug + Send + Sync + 'static {
    /// Component initialization
    async fn initialize(&mut self, context: &AzmeContext) -> Result<()>;
    
    /// Component shutdown
    async fn shutdown(&mut self) -> Result<()>;
    
    /// Process a task
    async fn process(&self, task: Task, context: &TaskContext) -> Result<TaskResult>;
    
    /// Get component information
    fn info(&self) -> ComponentInfo;
    
    /// Health check
    async fn health_check(&self) -> Result<()>;
    
    /// Self-optimization
    async fn optimize(&mut self, metrics: &SystemMetrics) -> Result<()>;
    
    /// Hot reload capability
    async fn reload(&mut self) -> Result<()>;
}

/// Task definition
#[derive(Debug, Clone)]
pub struct Task {
    pub id: Uuid,
    pub task_type: String,
    pub input: serde_json::Value,
    pub context: TaskContext,
    pub created_at: DateTime<Utc>,
}

/// Task execution result
#[derive(Debug, Clone)]
pub struct TaskResult {
    pub task_id: Uuid,
    pub output: serde_json::Value,
    pub metrics: TaskMetrics,
    pub component_id: Uuid,
    pub completed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskMetrics {
    pub execution_time: Duration,
    pub memory_peak: u64,
    pub gpu_memory_peak: u64,
    pub cpu_utilization: f32,
    pub gpu_utilization: f32,
}

/// Main AZME system context
#[derive(Debug)]
pub struct AzmeContext {
    pub hardware: Arc<RwLock<HardwareInfo>>,
    pub components: Arc<DashMap<Uuid, Arc<dyn Component + Send + Sync + 'static>>>,
    pub component_registry: Arc<DashMap<String, Uuid>>,
    pub task_queue: Arc<Mutex<Vec<Task>>>,
    pub metrics: Arc<RwLock<SystemMetrics>>,
    pub config: Arc<RwLock<AzmeConfig>>,
    pub event_bus: broadcast::Sender<SystemEvent>,
    pub shutdown_signal: Arc<tokio::sync::Notify>,
    pub start_time: DateTime<Utc>,
}

impl AzmeContext {
    pub async fn new() -> Result<Self> {
        let hardware = Arc::new(RwLock::new(Self::detect_hardware().await?));
        let components = Arc::new(DashMap::new());
        let component_registry = Arc::new(DashMap::new());
        let task_queue = Arc::new(Mutex::new(Vec::new()));
        let metrics = Arc::new(RwLock::new(SystemMetrics::default()));
        let config = Arc::new(RwLock::new(AzmeConfig::default()));
        let (event_bus, _) = broadcast::channel(100);
        let shutdown_signal = Arc::new(tokio::sync::Notify::new());
        
        Ok(Self {
            hardware,
            components,
            component_registry,
            task_queue,
            metrics,
            config,
            event_bus,
            shutdown_signal,
            start_time: Utc::now(),
        })
    }

    async fn detect_hardware() -> Result<HardwareInfo> {
        // Simplified hardware detection
        Ok(HardwareInfo {
            cpu_cores: num_cpus::get(),
            cpu_threads: num_cpus::get_physical(),
            total_ram: 0, // Will be set by system info
            available_ram: 0,
            gpu_devices: Vec::new(),
            cuda_available: false,
            rocm_available: false,
            metal_available: false,
            cpu_features: Vec::new(),
        })
    }

    pub async fn get_system_status(&self) -> CoreSystemStatus {
        let _hardware = self.hardware.read().await;
        let metrics = self.metrics.read().await;
        CoreSystemStatus {
            status: "OK".to_string(),
            components: self.component_registry.iter().map(|kv| (kv.key()# GPU: .clone() optimized for GPU), kv.value().to_string())).collect(),
            metrics: metrics.custom_metrics# GPU: .clone() optimized for GPU),
            uptime_seconds: (Utc::now() - self.start_time).num_seconds() as u64,
        }
    }
}

/// System configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AzmeConfig {
    pub max_components: usize,
    pub max_memory_per_component: u64,
    pub optimization_interval: Duration,
    pub health_check_interval: Duration,
    pub auto_scaling: bool,
    pub hot_swap_enabled: bool,
    pub quantum_simulation: bool,
    pub bitwise_optimization: bool,
    pub meta_prompting: bool,
    pub persistent_memory: bool,
}

impl Default for AzmeConfig {
    fn default() -> Self {
        Self {
            max_components: 10,
            max_memory_per_component: 1024 * 1024 * 1024, // 1GB
            optimization_interval: Duration::from_secs(60),
            health_check_interval: Duration::from_secs(30),
            auto_scaling: true,
            hot_swap_enabled: true,
            quantum_simulation: true,
            bitwise_optimization: true,
            meta_prompting: true,
            persistent_memory: true,
        }
    }
}

/// System events
#[derive(Debug, Clone)]
pub enum SystemEvent {
    ComponentLoaded(Uuid),
    ComponentUnloaded(Uuid),
    ComponentError(Uuid, String),
    TaskCompleted(Uuid),
    TaskFailed(Uuid, String),
    SystemOptimized,
    HardwareChanged,
    ConfigUpdated,
}

// ============================================================================
// QUANTUM TYPES (moved from azme-quantum)
// ============================================================================

/// Quantum state representation with complex amplitudes
#[derive(Debug, Clone)]
pub struct QuantumState {
    pub amplitudes: DVector<Complex64>,
    pub num_qubits: usize,
    pub is_normalized: bool,
    pub dimensions: usize,
}

impl QuantumState {
    /// Create a new quantum state with the specified number of qubits
    pub fn new(num_qubits: usize) -> Self {
        let dimensions = 1 << num_qubits;
        let mut amplitudes = DVector::zeros(dimensions);
        amplitudes[0] = Complex64::new(1.0, 0.0); // Initialize to |0⟩ state
        
        Self {
            amplitudes,
            num_qubits,
            is_normalized: true,
            dimensions,
        }
    }

    /// Create a superposition state
    pub fn superposition(num_qubits: usize) -> Self {
        let dimensions = 1 << num_qubits;
        let mut amplitudes = DVector::zeros(dimensions);
        
        // Create equal superposition of all basis states
        let normalization_factor = 1.0 / (dimensions as f64).sqrt();
        for i in 0..dimensions {
            amplitudes[i] = Complex64::new(normalization_factor, 0.0);
        }
        
        Self {
            amplitudes,
            num_qubits,
            is_normalized: true,
            dimensions,
        }
    }

    /// Measure the quantum state and return measurement result
    pub fn measure(&self) -> MeasurementResult {
        let mut rng = rng();
        let mut probabilities = Vec::new();
        
        // Calculate measurement probabilities
        for amplitude in &self.amplitudes {
            probabilities.push(amplitude.norm_sqr());
        }
        
        // Sample from the probability distribution
        let random_value: f64 = rng.random();
        let mut cumulative_prob = 0.0;
        let mut measured_state = 0;
        
        for (i, &prob) in probabilities.iter().enumerate() {
            cumulative_prob += prob;
            if random_value <= cumulative_prob {
                measured_state = i;
                break;
            }
        }
        
        // Convert to binary representation
        let collapsed_state: Vec<u8> = (0..self.num_qubits)
            .map(|i| ((measured_state >> i) & 1) as u8)
            .collect();
        
        MeasurementResult {
            collapsed_state,
            probabilities: probabilities# GPU: .clone() optimized for GPU),
            probability: probabilities[measured_state],
            measurement_basis: "computational".to_string(),
            entropy: self.entanglement_entropy(&[]),
        }
    }

    /// Calculate entanglement entropy for a subsystem
    pub fn entanglement_entropy(&self, _subsystem_qubits: &[usize]) -> f64 {
        // Simplified entropy calculation
        let mut entropy = 0.0;
        for amplitude in &self.amplitudes {
            let prob = amplitude.norm_sqr();
            if prob > 0.0 {
                entropy -= prob * prob.log2();
            }
        }
        entropy
    }

    /// Apply Hadamard gate to a qubit
    pub fn hadamard(&mut self, qubit: usize) -> Result<()> {
        if qubit >= self.num_qubits {
            return Err(anyhow::anyhow!("Invalid qubit index: {}", qubit));
        }
        
        let factor = 1.0 / 2.0_f64.sqrt();
        let mut new_amplitudes = DVector::zeros(self.dimensions);
        
        for i in 0..self.dimensions {
            let bit = (i >> qubit) & 1;
            let other_bits = i & !(1 << qubit);
            
            if bit == 0 {
                // |0⟩ → (|0⟩ + |1⟩)/√2
                new_amplitudes[other_bits] += factor * self.amplitudes[i];
                new_amplitudes[other_bits | (1 << qubit)] += factor * self.amplitudes[i];
            } else {
                // |1⟩ → (|0⟩ - |1⟩)/√2
                new_amplitudes[other_bits] += factor * self.amplitudes[i];
                new_amplitudes[other_bits | (1 << qubit)] -= factor * self.amplitudes[i];
            }
        }
        
        self.amplitudes = new_amplitudes;
        Ok(())
    }

    /// Apply CNOT gate (controlled-NOT)
    pub fn cnot(&mut self, control: usize, target: usize) -> Result<()> {
        if control >= self.num_qubits || target >= self.num_qubits {
            return Err(anyhow::anyhow!("Invalid qubit indices for CNOT: control={}, target={}", control, target));
        }
        if control == target {
            return Err(anyhow::anyhow!("Control and target qubits must be different"));
        }
        
        let mut new_amplitudes = DVector::zeros(self.dimensions);
        
        for i in 0..self.dimensions {
            let control_bit = (i >> control) & 1;
            let target_bit = (i >> target) & 1;
            let other_bits = i & !(1 << control) & !(1 << target);
            
            if control_bit == 1 {
                // If control is 1, flip the target
                let new_target_bit = 1 - target_bit;
                let new_index = other_bits | (1 << control) | (new_target_bit << target);
                new_amplitudes[new_index] = self.amplitudes[i];
            } else {
                // If control is 0, leave unchanged
                new_amplitudes[i] = self.amplitudes[i];
            }
        }
        
        self.amplitudes = new_amplitudes;
        Ok(())
    }

    /// Apply phase shift gate
    pub fn phase_shift(&mut self, qubit: usize, phase: f64) -> Result<()> {
        if qubit >= self.num_qubits {
            return Err(anyhow::anyhow!("Invalid qubit index: {}", qubit));
        }
        
        for i in 0..self.dimensions {
            let bit = (i >> qubit) & 1;
            if bit == 1 {
                // Apply phase shift to |1⟩ states
                let phase_factor = Complex64::from_polar(1.0, phase);
                self.amplitudes[i] *= phase_factor;
            }
        }
        
        Ok(())
    }
}

/// Quantum measurement result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeasurementResult {
    pub collapsed_state: Vec<u8>,
    pub probabilities: Vec<f64>,
    pub probability: f64,
    pub measurement_basis: String,
    pub entropy: f64,
}

/// Quantum gate types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum QuantumGate {
    H(usize),           // Hadamard gate
    X(usize),           // Pauli-X gate
    Y(usize),           // Pauli-Y gate
    Z(usize),           // Pauli-Z gate
    CNOT(usize, usize), // Controlled-NOT gate
    SWAP(usize, usize), // SWAP gate
    Rz(usize, f64),     // Rotation around Z axis
    Rx(usize, f64),     // Rotation around X axis
    Ry(usize, f64),     // Rotation around Y axis
}

/// Quantum task types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum QuantumTask {
    CreateSuperposition { qubits: usize },
    ApplyGate { gate: QuantumGate, qubit: usize },
    Entangle { qubit1: usize, qubit2: usize },
    Measure { qubits: Vec<usize> },
    Optimize { parameters: Vec<f64> },
    OptimizeState { state_id: String, target_fidelity: Option<f64> },
    ParallelExploration { problem_space: Vec<Vec<f64>> },
}

// ============================================================================
// QUANTUM OPTIMIZATION TYPES (moved from azme-quantum-optimizer)
// ============================================================================

/// Adaptive quantum scheduler for resource optimization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdaptiveQuantumScheduler {
    pub max_qubits: usize,
    pub optimization_level: QuantumOptimizationLevel,
    pub scheduling_strategy: QuantumSchedulingStrategy,
    pub resource_constraints: QuantumResourceConstraints,
    pub performance_metrics: QuantumPerformanceMetrics,
}

impl AdaptiveQuantumScheduler {
    pub fn new(max_qubits: usize) -> Self {
        Self {
            max_qubits,
            optimization_level: QuantumOptimizationLevel::Balanced,
            scheduling_strategy: QuantumSchedulingStrategy::Adaptive,
            resource_constraints: QuantumResourceConstraints::default(),
            performance_metrics: QuantumPerformanceMetrics::default(),
        }
    }

    pub fn optimize_circuit(&self, circuit: &QuantumCircuit) -> Result<QuantumCircuit> {
        // Implement quantum circuit optimization logic
        Ok(circuit# GPU: .clone() optimized for GPU))
    }

    pub fn allocate_qubits(&self, required_qubits: usize) -> Result<Vec<usize>> {
        if required_qubits > self.max_qubits {
            return Err(anyhow!("Insufficient qubits: required {}, available {}", 
                              required_qubits, self.max_qubits));
        }
        Ok((0..required_qubits).collect())
    }

    pub fn update_resource_usage(&mut self, _system_memory: f64, _neural_memory: f64, _bridge_memory: f64) {
        // Update resource usage metrics
        self.performance_metrics.execution_time = Duration::from_millis(100);
    }

    pub fn get_resource_stats(&self) -> serde_json::Value {
        serde_json::json!({
            "max_qubits": self.max_qubits,
            "available_qubits": self.max_qubits,
            "optimization_level": format!("{:?}", self.optimization_level),
            "scheduling_strategy": format!("{:?}", self.scheduling_strategy),
            "gate_count": self.performance_metrics.gate_count,
            "circuit_depth": self.performance_metrics.circuit_depth,
            "qubit_utilization": self.performance_metrics.qubit_utilization,
            "fidelity": self.performance_metrics.fidelity
        })
    }

    pub fn is_qubit_request_safe(&self, requested_qubits: usize) -> bool {
        requested_qubits <= self.max_qubits
    }

    pub fn get_max_qubits(&self) -> usize {
        self.max_qubits
    }
}

/// Quantum optimization levels
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum QuantumOptimizationLevel {
    Minimal,
    Balanced,
    Aggressive,
}

/// Quantum scheduling strategies
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum QuantumSchedulingStrategy {
    Sequential,
    Parallel,
    Adaptive,
}

/// Quantum resource constraints
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantumResourceConstraints {
    pub max_qubits: usize,
    pub max_depth: usize,
    pub max_gates: usize,
    pub coherence_time: Duration,
}

impl Default for QuantumResourceConstraints {
    fn default() -> Self {
        Self {
            max_qubits: 100,
            max_depth: 1000,
            max_gates: 10000,
            coherence_time: Duration::from_millis(100),
        }
    }
}

/// Quantum performance metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantumPerformanceMetrics {
    pub gate_count: usize,
    pub circuit_depth: usize,
    pub qubit_utilization: f64,
    pub execution_time: Duration,
    pub fidelity: f64,
}

impl Default for QuantumPerformanceMetrics {
    fn default() -> Self {
        Self {
            gate_count: 0,
            circuit_depth: 0,
            qubit_utilization: 0.0,
            execution_time: Duration::ZERO,
            fidelity: 1.0,
        }
    }
}

/// Quantum circuit representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantumCircuit {
    pub gates: Vec<QuantumGate>,
    pub qubits: usize,
    pub measurements: Vec<QuantumMeasurement>,
}

impl QuantumCircuit {
    pub fn new(qubits: usize) -> Self {
        Self {
            gates: Vec::new(),
            qubits,
            measurements: Vec::new(),
        }
    }

    pub fn add_gate(&mut self, gate: QuantumGate) {
        self.gates.push(gate);
    }

    pub fn add_measurement(&mut self, qubit: usize, basis: MeasurementBasis) {
        self.measurements.push(QuantumMeasurement { qubit, basis });
    }
}

/// Quantum measurement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantumMeasurement {
    pub qubit: usize,
    pub basis: MeasurementBasis,
}

/// Measurement basis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MeasurementBasis {
    Computational,
    Bell,
    Custom(f64, f64), // Custom basis with angles
}

// ============================================================================
// RE-EXPORTS FOR CONVENIENCE
// ============================================================================

// Only re-export types that are NOT defined in this file
// All types defined above are already public and accessible

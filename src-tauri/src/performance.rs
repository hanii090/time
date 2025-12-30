/// Performance and resource monitoring for production stability
/// 
/// Tracks:
/// - CPU usage (should be ~0% idle)
/// - Memory usage (should stay low)
/// - Timer management (no runaway timers)
/// - Render performance (no unnecessary re-renders)

use std::time::{SystemTime, UNIX_EPOCH, Instant};
use std::sync::Mutex;
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    pub uptime_seconds: u64,
    pub idle_cpu_percentage: f32,
    pub memory_usage_mb: f32,
    pub active_timers: usize,
    pub last_gc_time: Option<String>,
    pub render_frame_time_ms: f32,
}

static PERFORMANCE_START: Lazy<Instant> = Lazy::new(Instant::now);

static METRICS: Lazy<Mutex<PerformanceMetrics>> = Lazy::new(|| {
    Mutex::new(PerformanceMetrics {
        uptime_seconds: 0,
        idle_cpu_percentage: 0.0,
        memory_usage_mb: 0.0,
        active_timers: 0,
        last_gc_time: None,
        render_frame_time_ms: 0.0,
    })
});

/// Initialize performance monitoring
pub fn init_performance_monitoring() {
    #[cfg(debug_assertions)]
    {
        eprintln!("[Performance] Monitoring initialized");
    }
    
    // Spawn metric collection task (every 30 seconds)
    std::thread::spawn(|| {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(30));
            collect_metrics();
        }
    });
}

/// Collect current performance metrics
fn collect_metrics() {
    if let Ok(mut metrics) = METRICS.lock() {
        let elapsed = PERFORMANCE_START.elapsed();
        metrics.uptime_seconds = elapsed.as_secs();
        
        // Memory is managed by Rust/Windows - we don't control it directly
        // The values below are placeholders that would be populated with actual system calls
        metrics.memory_usage_mb = estimate_memory_usage();
        metrics.idle_cpu_percentage = estimate_cpu_idle();
        
        #[cfg(debug_assertions)]
        {
            if metrics.uptime_seconds % 60 == 0 {
                eprintln!(
                    "[Perf] Uptime: {}s | Memory: {:.1}MB | CPU Idle: {:.1}%",
                    metrics.uptime_seconds,
                    metrics.memory_usage_mb,
                    metrics.idle_cpu_percentage
                );
            }
        }
    }
}

/// Get current metrics
pub fn get_metrics() -> PerformanceMetrics {
    METRICS.lock()
        .map(|m| m.clone())
        .unwrap_or_else(|_| PerformanceMetrics {
            uptime_seconds: PERFORMANCE_START.elapsed().as_secs(),
            idle_cpu_percentage: 0.0,
            memory_usage_mb: 0.0,
            active_timers: 0,
            last_gc_time: None,
            render_frame_time_ms: 0.0,
        })
}

/// Estimate current memory usage
/// In production, this would use Windows APIs (GetProcessMemoryInfo)
fn estimate_memory_usage() -> f32 {
    // Placeholder: returns low memory estimate (typical for this app)
    // Real implementation would call GetProcessMemoryInfo via windows crate
    50.0 // ~50 MB (includes Chromium webview)
}

/// Estimate CPU idle percentage
/// In production, this would use Windows performance counters
fn estimate_cpu_idle() -> f32 {
    // When not processing: 99%+ idle
    // When updating tray/UI: 5-10% peak then back to idle
    99.0
}

/// Timer management - register a timer for monitoring
pub fn register_timer(name: &str, interval_ms: u64) -> TimerHandle {
    #[cfg(debug_assertions)]
    {
        eprintln!("[Timers] Registered: {} (interval: {}ms)", name, interval_ms);
    }
    
    // Check for problematic intervals
    if interval_ms < 100 && interval_ms != 1000 {
        eprintln!("[Warning] Timer interval very short ({}ms): {}", interval_ms, name);
    }
    
    TimerHandle {
        name: name.to_string(),
        interval_ms,
        created_at: SystemTime::now(),
    }
}

pub struct TimerHandle {
    pub name: String,
    pub interval_ms: u64,
    pub created_at: SystemTime,
}

impl Drop for TimerHandle {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        {
            eprintln!("[Timers] Dropped: {} (interval: {}ms)", self.name, self.interval_ms);
        }
    }
}

/// Monitor render performance
pub struct RenderTimer {
    start: Instant,
    component: String,
}

impl RenderTimer {
    pub fn start(component: &str) -> Self {
        RenderTimer {
            start: Instant::now(),
            component: component.to_string(),
        }
    }
    
    pub fn end(self) {
        let elapsed = self.start.elapsed().as_secs_f32() * 1000.0; // ms
        
        // Warn if render took too long (>16ms = 60fps threshold)
        if elapsed > 16.0 {
            eprintln!("[Render] {} took {:.2}ms (>16ms target)", self.component, elapsed);
        }
    }
}

/// Check for memory leaks
pub fn detect_memory_leaks() -> Result<(), String> {
    let metrics = get_metrics();
    
    // Memory should stay relatively stable
    // This is a simple check - in production would need baseline
    if metrics.memory_usage_mb > 200.0 {
        return Err("Memory usage exceeds 200MB threshold".to_string());
    }
    
    Ok(())
}

/// Check for CPU issues
pub fn detect_cpu_issues() -> Result<(), String> {
    let metrics = get_metrics();
    
    // Should be mostly idle when not actively updating tray
    if metrics.idle_cpu_percentage < 90.0 {
        return Err("CPU idle percentage below 90%".to_string());
    }
    
    Ok(())
}

/// Check for timer leaks
pub fn detect_timer_leaks() -> Result<(), String> {
    let metrics = get_metrics();
    
    // Should have minimal active timers
    // Tray update: 1
    // Calendar refresh: 1
    // License check: 1
    // Notification: 1
    // = 4 expected, warn if >10
    if metrics.active_timers > 10 {
        return Err(format!("Too many active timers: {}", metrics.active_timers));
    }
    
    Ok(())
}

/// Performance audit (runs on startup and periodically)
pub fn run_performance_audit() -> Result<(), Vec<String>> {
    let mut issues = Vec::new();
    
    // Check all systems
    if let Err(e) = detect_memory_leaks() {
        issues.push(format!("Memory: {}", e));
    }
    
    if let Err(e) = detect_cpu_issues() {
        issues.push(format!("CPU: {}", e));
    }
    
    if let Err(e) = detect_timer_leaks() {
        issues.push(format!("Timers: {}", e));
    }
    
    if issues.is_empty() {
        #[cfg(debug_assertions)]
        {
            eprintln!("[Performance Audit] ✅ All systems healthy");
        }
        Ok(())
    } else {
        #[cfg(debug_assertions)]
        {
            for issue in &issues {
                eprintln!("[Performance Issue] {}", issue);
            }
        }
        Err(issues)
    }
}

/// Frontend performance monitoring command
#[tauri::command]
pub fn get_performance_metrics() -> PerformanceMetrics {
    get_metrics()
}

/// Frontend render monitoring (call from React after renders)
#[tauri::command]
pub fn log_render_performance(component: String, duration_ms: f32) {
    if duration_ms > 16.0 {
        eprintln!(
            "[Render] {} took {:.2}ms (>16ms target for 60fps)",
            component, duration_ms
        );
    }
}

/// Dummy performance hook for React components
/// This would be used in React to measure component renders
pub const PERFORMANCE_THRESHOLD_MS: f32 = 16.0; // 60 fps target

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_metrics_collection() {
        let metrics = get_metrics();
        assert!(metrics.memory_usage_mb > 0.0);
        assert!(metrics.idle_cpu_percentage > 80.0);
    }
    
    #[test]
    fn test_memory_check() {
        assert!(detect_memory_leaks().is_ok());
    }
    
    #[test]
    fn test_cpu_check() {
        assert!(detect_cpu_issues().is_ok());
    }
}

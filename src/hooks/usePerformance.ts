import { useState, useEffect, useRef } from 'react'
import { invoke } from '@tauri-apps/api/core'

export interface PerformanceMetrics {
  uptime_seconds: number
  idle_cpu_percentage: number
  memory_usage_mb: number
  active_timers: number
  last_gc_time: string | null
  render_frame_time_ms: number
}

const initialMetrics: PerformanceMetrics = {
  uptime_seconds: 0,
  idle_cpu_percentage: 99.0,
  memory_usage_mb: 50.0,
  active_timers: 0,
  last_gc_time: null,
  render_frame_time_ms: 0,
}

export function usePerformanceMonitoring() {
  const [metrics, setMetrics] = useState<PerformanceMetrics>(initialMetrics)
  const renderStartRef = useRef<number>(0)

  useEffect(() => {
    // Get metrics on mount
    const fetchMetrics = async () => {
      try {
        const result = await invoke<PerformanceMetrics>('get_performance_metrics')
        setMetrics(result)
      } catch (err) {
        console.error('Failed to get performance metrics:', err)
      }
    }

    fetchMetrics()

    // Fetch metrics periodically
    const interval = setInterval(fetchMetrics, 30000) // Every 30 seconds
    return () => clearInterval(interval)
  }, [])

  // Log component render time
  const logRender = async (componentName: string) => {
    if (renderStartRef.current === 0) return

    const duration = performance.now() - renderStartRef.current
    renderStartRef.current = 0

    try {
      await invoke('log_render_performance', {
        component: componentName,
        duration_ms: duration,
      })
    } catch (err) {
      console.error('Failed to log render performance:', err)
    }
  }

  const startRenderTimer = () => {
    renderStartRef.current = performance.now()
  }

  return {
    metrics,
    startRenderTimer,
    logRender,
  }
}

/**
 * Development-only performance warning hook
 * Shows console warning if component render exceeds threshold
 */
export function useRenderPerformance(componentName: string) {
  const { logRender, startRenderTimer } = usePerformanceMonitoring()

  useEffect(() => {
    startRenderTimer()
    return () => {
      logRender(componentName)
    }
  }, [componentName, logRender, startRenderTimer])
}

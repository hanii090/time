import { useRef, useEffect, useState } from 'react'

interface TimeScrollerProps {
  currentTime: Date
  timeOffsetHours?: number
  onOffsetChange?: (offset: number) => void
}

export default function TimeScroller({ currentTime, timeOffsetHours = 0, onOffsetChange }: TimeScrollerProps) {
  const containerRef = useRef<HTMLDivElement>(null)
  const sliderRef = useRef<HTMLInputElement>(null)
  const [isDragging, setIsDragging] = useState(false)
  const [dragStart, setDragStart] = useState<{ x: number; offset: number } | null>(null)

  const hour = (currentTime.getHours() + timeOffsetHours + 24) % 24
  const isDaytime = hour >= 6 && hour < 18

  // Handle slider change
  const handleSliderChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const value = parseInt(e.target.value)
    const offset = value - currentTime.getHours()
    onOffsetChange?.(offset)
  }

  // Handle scroll wheel
  const handleWheel = (e: WheelEvent) => {
    e.preventDefault()
    
    const delta = e.deltaY > 0 ? -1 : 1 // Invert: scroll down = future time
    const newOffset = timeOffsetHours + delta
    
    // Clamp to -24 to +24
    const clampedOffset = Math.max(-24, Math.min(24, newOffset))
    onOffsetChange?.(clampedOffset)
  }

  // Handle mouse down for drag
  const handleMouseDown = (e: React.MouseEvent<HTMLInputElement>) => {
    setIsDragging(true)
    setDragStart({ x: e.clientX, offset: timeOffsetHours })
  }

  // Handle mouse move during drag
  const handleMouseMove = (e: React.MouseEvent<HTMLInputElement>) => {
    if (!isDragging || !dragStart) return

    const deltaX = e.clientX - dragStart.x
    const pixelsPerHour = 2 // Adjust sensitivity
    const hourDelta = Math.round(deltaX / pixelsPerHour)
    const newOffset = dragStart.offset + hourDelta

    // Clamp to -24 to +24
    const clampedOffset = Math.max(-24, Math.min(24, newOffset))
    onOffsetChange?.(clampedOffset)
  }

  // Handle mouse up
  const handleMouseUp = () => {
    setIsDragging(false)
    setDragStart(null)
  }

  // Handle keyboard (arrow keys)
  const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    let newOffset = timeOffsetHours
    
    if (e.key === 'ArrowRight' || e.key === 'ArrowUp') {
      e.preventDefault()
      newOffset = timeOffsetHours + 1
    } else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') {
      e.preventDefault()
      newOffset = timeOffsetHours - 1
    }
    
    // Clamp to -24 to +24
    const clampedOffset = Math.max(-24, Math.min(24, newOffset))
    if (clampedOffset !== timeOffsetHours) {
      onOffsetChange?.(clampedOffset)
    }
  }

  // Add wheel listener to container
  useEffect(() => {
    const container = containerRef.current
    if (!container) return

    container.addEventListener('wheel', handleWheel, { passive: false })
    return () => container.removeEventListener('wheel', handleWheel)
  }, [timeOffsetHours, onOffsetChange])

  // Add global mouse up listener
  useEffect(() => {
    if (!isDragging) return

    document.addEventListener('mouseup', handleMouseUp)
    return () => document.removeEventListener('mouseup', handleMouseUp)
  }, [isDragging])

  // Determine offset display
  const offsetHours = Math.abs(timeOffsetHours)
  const offsetSign = timeOffsetHours > 0 ? '+' : timeOffsetHours < 0 ? '-' : ''
  const offsetDisplay = timeOffsetHours === 0 ? 'NOW' : `${offsetSign}${offsetHours}h`

  return (
    <div ref={containerRef} className="px-6 py-4 time-scroller select-none" style={{ userSelect: 'none' }}>
      <div className="flex flex-col gap-3">
        {/* Hour marker visualization */}
        <div className="flex items-center gap-2">
          <div className="flex-1 flex gap-1 h-8">
            {Array.from({ length: 24 }).map((_, i) => {
              const displayHour = (i + timeOffsetHours + 24) % 24
              const isActive = displayHour === hour
              return (
                <div
                  key={i}
                  className={`flex-1 rounded-sm transition-all ${
                    isActive
                      ? `${isDaytime ? 'bg-yellow-400' : 'bg-blue-400'} h-full`
                      : 'bg-slate-700/50 h-1.5 self-center'
                  }`}
                />
              )
            })}
          </div>
        </div>

        {/* Slider input with enhanced drag */}
        <div className="relative">
          <input
            ref={sliderRef}
            type="range"
            min="0"
            max="23"
            value={hour}
            onChange={handleSliderChange}
            onMouseDown={handleMouseDown}
            onMouseMove={handleMouseMove}
            onMouseUp={handleMouseUp}
            onKeyDown={handleKeyDown}
            className="w-full h-2 bg-slate-700 rounded-lg appearance-none cursor-pointer slider"
            style={{
              background: `linear-gradient(to right, rgb(30, 41, 59) 0%, ${
                isDaytime ? 'rgb(250, 204, 21)' : 'rgb(96, 165, 250)'
              } ${((hour + 1) / 24) * 100}%, rgb(30, 41, 59) ${((hour + 1) / 24) * 100}%, rgb(30, 41, 59) 100%)`,
            }}
          />
          {/* Offset display */}
          <div className="absolute -bottom-6 left-0 right-0 text-center">
            <span className="text-xs font-medium text-slate-300 bg-slate-800/50 px-2 py-1 rounded">
              {offsetDisplay}
            </span>
          </div>
        </div>

        {/* Labels */}
        <div className="text-xs text-slate-400 flex justify-between px-1 mt-2">
          <span>0</span>
          <span>6</span>
          <span>12</span>
          <span>18</span>
          <span>24</span>
        </div>

        {/* Info text */}
        <div className="text-xs text-slate-500 text-center">
          {timeOffsetHours === 0 ? (
            <span>Showing current time</span>
          ) : timeOffsetHours > 0 ? (
            <span>{timeOffsetHours} hour{timeOffsetHours !== 1 ? 's' : ''} in the future</span>
          ) : (
            <span>{Math.abs(timeOffsetHours)} hour{Math.abs(timeOffsetHours) !== 1 ? 's' : ''} in the past</span>
          )}
        </div>
      </div>

      <style>{`
        .slider {
          cursor: pointer;
          transition: background 0.1s ease;
        }

        .slider::-webkit-slider-thumb {
          appearance: none;
          width: 18px;
          height: 18px;
          border-radius: 50%;
          background: white;
          cursor: grab;
          box-shadow: 0 2px 8px rgba(0, 0, 0, 0.4);
          transition: transform 0.1s ease;
        }

        .slider::-webkit-slider-thumb:active {
          cursor: grabbing;
          transform: scale(1.1);
        }

        .slider::-moz-range-thumb {
          width: 18px;
          height: 18px;
          border-radius: 50%;
          background: white;
          cursor: grab;
          border: none;
          box-shadow: 0 2px 8px rgba(0, 0, 0, 0.4);
          transition: transform 0.1s ease;
        }

        .slider::-moz-range-thumb:active {
          cursor: grabbing;
          transform: scale(1.1);
        }

        .slider:focus {
          outline: none;
          box-shadow: 0 0 0 2px rgba(96, 165, 250, 0.3);
        }
      `}</style>
    </div>
  )
}


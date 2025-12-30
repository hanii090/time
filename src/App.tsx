import { useEffect, useRef } from 'react'
import { invoke } from '@tauri-apps/api/core'
import PopoverWindow from './components/PopoverWindow'
import UpdateNotification from './components/UpdateNotification'
import './App.css'

export default function App() {
  const appRef = useRef<HTMLDivElement>(null)

  useEffect(() => {
    const handleClickOutside = (event: MouseEvent) => {
      if (appRef.current && !appRef.current.contains(event.target as Node)) {
        // Hide window on outside click
        invoke('close_window').catch(() => {})
      }
    }

    document.addEventListener('mousedown', handleClickOutside)
    return () => document.removeEventListener('mousedown', handleClickOutside)
  }, [])

  return (
    <div ref={appRef} className="w-full h-full bg-transparent">
      <PopoverWindow />
      <UpdateNotification />
    </div>
  )
}

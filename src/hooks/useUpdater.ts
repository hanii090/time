import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

export interface UpdateStatus {
  available: boolean;
  current_version: string;
  latest_version: string | null;
  downloading: boolean;
  downloaded: boolean;
  error: string | null;
}

const initialState: UpdateStatus = {
  available: false,
  current_version: '0.1.0',
  latest_version: null,
  downloading: false,
  downloaded: false,
  error: null,
};

export function useUpdater() {
  const [status, setStatus] = useState<UpdateStatus>(initialState);

  // Check for updates on mount
  useEffect(() => {
    const checkUpdates = async () => {
      try {
        const result = await invoke<UpdateStatus>('get_update_status');
        setStatus(result);
      } catch (err) {
        console.error('Failed to get update status:', err);
      }
    };

    checkUpdates();

    // Listen for update events from the backend
    const unlistenAvailable = listen<{
      version: string;
      body: string;
    }>('update_available', (event) => {
      setStatus((prev) => ({
        ...prev,
        available: true,
        latest_version: event.payload.version,
      }));
    });

    const unlistenReady = listen<{
      version: string;
      message: string;
    }>('update_ready', (event) => {
      setStatus((prev) => ({
        ...prev,
        downloading: false,
        downloaded: true,
        latest_version: event.payload.version,
      }));
    });

    return () => {
      unlistenAvailable.then((f) => f());
      unlistenReady.then((f) => f());
    };
  }, []);

  const checkForUpdates = async () => {
    try {
      const result = await invoke<UpdateStatus>('check_updates');
      setStatus(result);
    } catch (err) {
      console.error('Failed to check for updates:', err);
      setStatus((prev) => ({
        ...prev,
        error: 'Failed to check for updates',
      }));
    }
  };

  const installUpdate = async () => {
    try {
      setStatus((prev) => ({
        ...prev,
        downloading: true,
      }));
      await invoke('install_update');
      // App will restart after this
    } catch (err) {
      console.error('Failed to install update:', err);
      setStatus((prev) => ({
        ...prev,
        error: 'Failed to install update',
        downloading: false,
      }));
    }
  };

  return {
    status,
    checkForUpdates,
    installUpdate,
  };
}

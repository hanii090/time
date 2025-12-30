import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

interface NotificationSettings {
  enabled: boolean;
  minutes_before: number;
  quiet_hours_enabled: boolean;
  quiet_hours_start: number;
  quiet_hours_end: number;
}

export default function NotificationSettings() {
  const [settings, setSettings] = useState<NotificationSettings>({
    enabled: true,
    minutes_before: 10,
    quiet_hours_enabled: true,
    quiet_hours_start: 22,
    quiet_hours_end: 8,
  });
  const [loading, setLoading] = useState(false);
  const [message, setMessage] = useState<string | null>(null);

  // Load settings on mount
  useEffect(() => {
    loadSettings();
  }, []);

  const loadSettings = async () => {
    try {
      const loaded: NotificationSettings = await invoke(
        'get_notification_settings',
      );
      setSettings(loaded);
    } catch (error) {
      console.error('Failed to load notification settings:', error);
    }
  };

  const saveSettings = async () => {
    setLoading(true);
    try {
      await invoke('set_notification_settings', { settings });
      setMessage('Settings saved successfully!');
      setTimeout(() => setMessage(null), 3000);
    } catch (error) {
      console.error('Failed to save notification settings:', error);
      setMessage(`Error: ${error}`);
      setTimeout(() => setMessage(null), 5000);
    } finally {
      setLoading(false);
    }
  };

  const formatHour = (hour: number) => {
    if (hour === 0) return '12:00 AM';
    if (hour < 12) return `${hour}:00 AM`;
    if (hour === 12) return '12:00 PM';
    return `${hour - 12}:00 PM`;
  };

  return (
    <div className="space-y-6">
      <h3 className="text-lg font-semibold text-gray-900 dark:text-gray-100">
        Notification Settings
      </h3>

      {/* Enable/Disable Notifications */}
      <div className="flex items-center justify-between">
        <div>
          <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
            Enable Notifications
          </label>
          <p className="text-xs text-gray-500 dark:text-gray-400 mt-1">
            Receive toast notifications for upcoming calendar events
          </p>
        </div>
        <button
          onClick={() => setSettings({ ...settings, enabled: !settings.enabled })}
          className={`relative inline-flex h-6 w-11 items-center rounded-full transition-colors ${
            settings.enabled
              ? 'bg-blue-600'
              : 'bg-gray-300 dark:bg-gray-600'
          }`}
        >
          <span
            className={`inline-block h-4 w-4 transform rounded-full bg-white transition-transform ${
              settings.enabled ? 'translate-x-6' : 'translate-x-1'
            }`}
          />
        </button>
      </div>

      {/* Notification Timing */}
      <div>
        <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
          Notify {settings.minutes_before} minutes before event
        </label>
        <input
          type="range"
          min="1"
          max="60"
          value={settings.minutes_before}
          onChange={(e) =>
            setSettings({
              ...settings,
              minutes_before: parseInt(e.target.value),
            })
          }
          disabled={!settings.enabled}
          className="w-full h-2 bg-gray-200 dark:bg-gray-600 rounded-lg appearance-none cursor-pointer disabled:opacity-50"
        />
        <div className="flex justify-between text-xs text-gray-500 dark:text-gray-400 mt-1">
          <span>1 min</span>
          <span>{settings.minutes_before} min</span>
          <span>60 min</span>
        </div>
      </div>

      {/* Quiet Hours */}
      <div className="space-y-3 border-t pt-4">
        <div className="flex items-center justify-between">
          <label className="block text-sm font-medium text-gray-700 dark:text-gray-300">
            Quiet Hours
          </label>
          <button
            onClick={() =>
              setSettings({
                ...settings,
                quiet_hours_enabled: !settings.quiet_hours_enabled,
              })
            }
            disabled={!settings.enabled}
            className={`relative inline-flex h-6 w-11 items-center rounded-full transition-colors disabled:opacity-50 ${
              settings.quiet_hours_enabled
                ? 'bg-blue-600'
                : 'bg-gray-300 dark:bg-gray-600'
            }`}
          >
            <span
              className={`inline-block h-4 w-4 transform rounded-full bg-white transition-transform ${
                settings.quiet_hours_enabled ? 'translate-x-6' : 'translate-x-1'
              }`}
            />
          </button>
        </div>

        {settings.quiet_hours_enabled && (
          <div className="space-y-3">
            <p className="text-xs text-gray-600 dark:text-gray-400">
              No notifications between {formatHour(settings.quiet_hours_start)} and{' '}
              {formatHour(settings.quiet_hours_end)}
            </p>

            {/* Start Time */}
            <div>
              <label className="block text-xs font-medium text-gray-700 dark:text-gray-300 mb-1">
                Start Time: {formatHour(settings.quiet_hours_start)}
              </label>
              <input
                type="range"
                min="0"
                max="23"
                value={settings.quiet_hours_start}
                onChange={(e) =>
                  setSettings({
                    ...settings,
                    quiet_hours_start: parseInt(e.target.value),
                  })
                }
                className="w-full h-2 bg-gray-200 dark:bg-gray-600 rounded-lg appearance-none cursor-pointer"
              />
            </div>

            {/* End Time */}
            <div>
              <label className="block text-xs font-medium text-gray-700 dark:text-gray-300 mb-1">
                End Time: {formatHour(settings.quiet_hours_end)}
              </label>
              <input
                type="range"
                min="0"
                max="23"
                value={settings.quiet_hours_end}
                onChange={(e) =>
                  setSettings({
                    ...settings,
                    quiet_hours_end: parseInt(e.target.value),
                  })
                }
                className="w-full h-2 bg-gray-200 dark:bg-gray-600 rounded-lg appearance-none cursor-pointer"
              />
            </div>
          </div>
        )}
      </div>

      {/* Save Button */}
      <div className="flex gap-2 pt-4 border-t">
        <button
          onClick={saveSettings}
          disabled={loading}
          className="flex-1 bg-blue-600 hover:bg-blue-700 disabled:opacity-50 text-white font-medium py-2 px-4 rounded-lg transition-colors"
        >
          {loading ? 'Saving...' : 'Save Settings'}
        </button>
      </div>

      {/* Status Message */}
      {message && (
        <div
          className={`text-sm py-2 px-3 rounded ${
            message.includes('Error')
              ? 'bg-red-100 text-red-700 dark:bg-red-900 dark:text-red-200'
              : 'bg-green-100 text-green-700 dark:bg-green-900 dark:text-green-200'
          }`}
        >
          {message}
        </div>
      )}
    </div>
  );
}

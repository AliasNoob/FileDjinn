import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import "../styles/FilterModeSelector.css";

interface Settings {
  filter_mode: string;
  hash_algorithm: string;
  max_hash_threads: number;
  photo_extensions: string[];
  raw_photo_extensions: string[];
  video_extensions: string[];
  document_extensions: string[];
  code_extensions: string[];
}

function FilterModeSelector() {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    loadSettings();
  }, []);

  const loadSettings = async () => {
    try {
      const result = await invoke<Settings>("get_settings");
      setSettings(result);
    } catch (err) {
      console.error("Failed to load settings:", err);
    } finally {
      setLoading(false);
    }
  };

  const handleModeChange = async (mode: string) => {
    if (!settings) return;

    const newSettings = { ...settings, filter_mode: mode };
    setSettings(newSettings);

    try {
      await invoke("save_settings", { dto: newSettings });
    } catch (err) {
      console.error("Failed to save settings:", err);
    }
  };

  if (loading) {
    return <div className="filter-mode-selector loading">Loading settings...</div>;
  }

  if (!settings) {
    return <div className="filter-mode-selector error">Failed to load settings</div>;
  }

  const allExtensions = [
    ...settings.photo_extensions,
    ...settings.raw_photo_extensions,
    ...settings.video_extensions,
    ...settings.document_extensions,
    ...settings.code_extensions,
  ].sort();

  return (
    <div className="filter-mode-selector">
      <h2>🔍 File Filtering Mode</h2>
      
      <div className="mode-options">
        <label className={`mode-option ${settings.filter_mode === "known" ? "selected" : ""}`}>
          <input
            type="radio"
            name="filterMode"
            value="known"
            checked={settings.filter_mode === "known"}
            onChange={() => handleModeChange("known")}
          />
          <div className="mode-content">
            <h3>Mode A — Known File Types (Recommended)</h3>
            <p>
              Only process recognized file types: photos, RAW images, videos,
              documents, and code files. Unknown extensions are ignored.
            </p>
            <details className="extension-details">
              <summary>View supported extensions ({allExtensions.length})</summary>
              <div className="extension-list">
                <div className="extension-group">
                  <strong>Photos:</strong> {settings.photo_extensions.join(", ")}
                </div>
                <div className="extension-group">
                  <strong>RAW:</strong> {settings.raw_photo_extensions.join(", ")}
                </div>
                <div className="extension-group">
                  <strong>Videos:</strong> {settings.video_extensions.join(", ")}
                </div>
                <div className="extension-group">
                  <strong>Documents:</strong> {settings.document_extensions.join(", ")}
                </div>
                <div className="extension-group">
                  <strong>Code:</strong> {settings.code_extensions.join(", ")}
                </div>
              </div>
            </details>
          </div>
        </label>

        <label className={`mode-option ${settings.filter_mode === "all" ? "selected" : ""}`}>
          <input
            type="radio"
            name="filterMode"
            value="all"
            checked={settings.filter_mode === "all"}
            onChange={() => handleModeChange("all")}
          />
          <div className="mode-content">
            <h3>Mode B — All Files</h3>
            <p>
              Process all files regardless of extension. Useful for complete
              backup consolidation. Deduplication still applies via content hashing.
            </p>
          </div>
        </label>
      </div>

      <div className="settings-info">
        <p>
          <strong>Hash Algorithm:</strong> {settings.hash_algorithm.toUpperCase()}
          <span className="info-badge">Fast & Secure</span>
        </p>
      </div>
    </div>
  );
}

export default FilterModeSelector;

import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import FolderSelector from "./components/FolderSelector";
import FilterModeSelector from "./components/FilterModeSelector";
import ScanProgress from "./components/ScanProgress";
import ReviewTable from "./components/ReviewTable";
import CopyExecution from "./components/CopyExecution";
import { useAppStore } from "./stores/appStore";
import "./styles/App.css";

type AppPhase = "setup" | "scanning" | "review" | "copying" | "complete";

function App() {
  const [phase, setPhase] = useState<AppPhase>("setup");
  const {
    primaryFolder,
    sourceFolders,
    setPrimaryFolder,
    setSourceFolders,
    setScanResults,
    summary,
    setSummary,
    progress,
    setProgress,
    copyResults,
    setCopyResults,
  } = useAppStore();

  // Sync folders from backend on startup
  useEffect(() => {
    const syncFolders = async () => {
      try {
        const [primary, sources] = await invoke<[string | null, string[]]>("get_current_folders");
        if (primary) setPrimaryFolder(primary);
        if (sources.length > 0) setSourceFolders(sources);
      } catch (err) {
        console.error("Failed to sync folders:", err);
      }
    };
    syncFolders();
  }, [setPrimaryFolder, setSourceFolders]);

  // Listen for progress updates from Rust backend
  useEffect(() => {
    const unlisten = listen<{
      phase: string;
      current: number;
      total: number;
      current_file: string | null;
    }>("scan-progress", (event) => {
      setProgress({
        phase: event.payload.phase,
        current: event.payload.current,
        total: event.payload.total,
        currentFile: event.payload.current_file,
      });
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, [setProgress]);

  const handleStartScan = async () => {
    try {
      setPhase("scanning");
      const result = await invoke<{
        primary_files_scanned: number;
        source_files_scanned: number;
        new_files: number;
        duplicate_files: number;
        excluded_files: number;
        total_size_to_copy: number;
      }>("start_scan");

      setSummary({
        primaryFilesScanned: result.primary_files_scanned,
        sourceFilesScanned: result.source_files_scanned,
        newFiles: result.new_files,
        duplicateFiles: result.duplicate_files,
        excludedFiles: result.excluded_files,
        totalSizeToCopy: result.total_size_to_copy,
      });

      // Fetch scan results
      const results = await invoke<ScanResult[]>("get_scan_results");
      setScanResults(results);
      setPhase("review");
    } catch (error) {
      console.error("Scan failed:", error);
      setPhase("setup");
      alert(`Scan failed: ${error}`);
    }
  };

  const handleExecuteCopy = async () => {
    try {
      setPhase("copying");
      const results = await invoke<CopyResult[]>("execute_copy");
      setCopyResults(results);
      setPhase("complete");
    } catch (error) {
      console.error("Copy failed:", error);
      alert(`Copy failed: ${error}`);
      setPhase("review");
    }
  };

  const handleCancel = async () => {
    try {
      await invoke("cancel_operation");
      setPhase("setup");
    } catch (error) {
      console.error("Cancel failed:", error);
    }
  };

  const handleReset = () => {
    setScanResults([]);
    setCopyResults([]);
    setSummary(null);
    setPhase("setup");
  };

  const canStartScan = primaryFolder && sourceFolders.length > 0;

  return (
    <div className="app">
      <header className="app-header">
        <h1>🧞 FileDjinn</h1>
        <p className="subtitle">Local File Deduplication & Merge Tool</p>
      </header>

      <main className="app-main">
        {phase === "setup" && (
          <div className="setup-phase">
            <FolderSelector />
            <FilterModeSelector />
            
            <div className="action-bar">
              <button
                className="btn btn-primary btn-large"
                onClick={handleStartScan}
                disabled={!canStartScan}
              >
                Start Scan
              </button>
              {!canStartScan && (
                <p className="hint">
                  Select a primary folder and at least one source folder to begin.
                </p>
              )}
            </div>
          </div>
        )}

        {phase === "scanning" && (
          <div className="scanning-phase">
            <ScanProgress progress={progress} />
            <button className="btn btn-danger" onClick={handleCancel}>
              Cancel
            </button>
          </div>
        )}

        {phase === "review" && (
          <div className="review-phase">
            <ReviewTable
              summary={summary}
              onExecute={handleExecuteCopy}
              onBack={handleReset}
            />
          </div>
        )}

        {phase === "copying" && (
          <div className="copying-phase">
            <ScanProgress progress={progress} />
            <p>Copying files... Please wait.</p>
          </div>
        )}

        {phase === "complete" && (
          <CopyExecution results={copyResults} onReset={handleReset} />
        )}
      </main>

      <footer className="app-footer">
        <p>FileDjinn v1.0.0 — Content-based deduplication</p>
      </footer>
    </div>
  );
}

// Type definitions
interface ScanResult {
  id: number;
  source_path: string;
  hash: string;
  size: number;
  category: string;
  status: string;
  destination_path: string | null;
  excluded: boolean;
}

interface CopyResult {
  source_path: string;
  destination_path: string;
  hash: string;
  status: string;
  error_message: string | null;
}

export default App;

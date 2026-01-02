import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";
import "../styles/CopyExecution.css";

interface CopyResult {
  source_path: string;
  destination_path: string;
  hash: string;
  status: string;
  error_message: string | null;
}

interface CopyExecutionProps {
  results: CopyResult[];
  onReset: () => void;
}

function CopyExecution({ results, onReset }: CopyExecutionProps) {
  const [exporting, setExporting] = useState(false);

  const copiedCount = results.filter((r) => r.status === "Copied").length;
  const skippedCount = results.filter((r) => r.status === "Skipped").length;
  const failedCount = results.filter((r) => r.status === "Failed").length;

  const handleExport = async (format: "csv" | "json") => {
    try {
      setExporting(true);
      
      const path = await save({
        title: "Export Log",
        defaultPath: `filedjinn_log.${format}`,
        filters: [
          {
            name: format.toUpperCase(),
            extensions: [format],
          },
        ],
      });

      if (path) {
        await invoke("export_log", { path, format });
        alert(`Log exported successfully to ${path}`);
      }
    } catch (err) {
      console.error("Export failed:", err);
      alert(`Export failed: ${err}`);
    } finally {
      setExporting(false);
    }
  };

  const getFileName = (path: string) => {
    const parts = path.split(/[/\\]/);
    return parts[parts.length - 1];
  };

  return (
    <div className="copy-execution">
      <div className="completion-header">
        <h2>✅ Copy Operation Complete</h2>
      </div>

      <div className="results-summary">
        <div className="result-stat success">
          <span className="stat-icon">✓</span>
          <span className="stat-value">{copiedCount}</span>
          <span className="stat-label">Files Copied</span>
        </div>
        <div className="result-stat warning">
          <span className="stat-icon">⊘</span>
          <span className="stat-value">{skippedCount}</span>
          <span className="stat-label">Skipped</span>
        </div>
        <div className="result-stat error">
          <span className="stat-icon">✕</span>
          <span className="stat-value">{failedCount}</span>
          <span className="stat-label">Failed</span>
        </div>
      </div>

      {failedCount > 0 && (
        <div className="failed-files">
          <h3>⚠️ Failed Operations</h3>
          <ul>
            {results
              .filter((r) => r.status === "Failed")
              .map((r, idx) => (
                <li key={idx}>
                  <span className="file-name">{getFileName(r.source_path)}</span>
                  <span className="error-msg">{r.error_message}</span>
                </li>
              ))}
          </ul>
        </div>
      )}

      <div className="export-section">
        <h3>📋 Export Audit Log</h3>
        <p>Download a complete log of all copy operations for your records.</p>
        <div className="export-buttons">
          <button
            className="btn btn-secondary"
            onClick={() => handleExport("csv")}
            disabled={exporting}
          >
            Export as CSV
          </button>
          <button
            className="btn btn-secondary"
            onClick={() => handleExport("json")}
            disabled={exporting}
          >
            Export as JSON
          </button>
        </div>
      </div>

      <div className="results-table-container">
        <h3>📄 Operation Details</h3>
        <table className="results-table">
          <thead>
            <tr>
              <th>Status</th>
              <th>Source</th>
              <th>Destination</th>
              <th>Message</th>
            </tr>
          </thead>
          <tbody>
            {results.slice(0, 100).map((result, idx) => (
              <tr key={idx} className={result.status.toLowerCase()}>
                <td>
                  <span className={`status-badge ${result.status.toLowerCase()}`}>
                    {result.status}
                  </span>
                </td>
                <td title={result.source_path}>
                  {getFileName(result.source_path)}
                </td>
                <td title={result.destination_path}>
                  {getFileName(result.destination_path)}
                </td>
                <td className="error-cell">{result.error_message || "-"}</td>
              </tr>
            ))}
          </tbody>
        </table>
        {results.length > 100 && (
          <p className="truncation-notice">
            Showing first 100 of {results.length} results. Export full log for complete details.
          </p>
        )}
      </div>

      <div className="action-bar">
        <button className="btn btn-primary btn-large" onClick={onReset}>
          Start New Scan
        </button>
      </div>
    </div>
  );
}

export default CopyExecution;

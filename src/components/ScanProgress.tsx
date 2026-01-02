import "../styles/ScanProgress.css";

interface Progress {
  phase: string;
  current: number;
  total: number;
  currentFile: string | null;
}

interface ScanProgressProps {
  progress: Progress;
}

function ScanProgress({ progress }: ScanProgressProps) {
  const percentage = progress.total > 0 
    ? Math.round((progress.current / progress.total) * 100)
    : 0;

  const formatNumber = (num: number) => {
    return num.toLocaleString();
  };

  const truncatePath = (path: string | null, maxLength: number = 60) => {
    if (!path) return "";
    if (path.length <= maxLength) return path;
    
    const parts = path.split(/[/\\]/);
    if (parts.length <= 2) return "..." + path.slice(-maxLength + 3);
    
    const filename = parts[parts.length - 1];
    const parentDir = parts[parts.length - 2];
    return `.../${parentDir}/${filename}`;
  };

  return (
    <div className="scan-progress">
      <div className="progress-header">
        <h2>⏳ {progress.phase}</h2>
        {progress.total > 0 && (
          <span className="progress-stats">
            {formatNumber(progress.current)} / {formatNumber(progress.total)} files
          </span>
        )}
      </div>

      <div className="progress-bar-container">
        <div 
          className="progress-bar"
          style={{ width: `${percentage}%` }}
        >
          <span className="progress-percentage">{percentage}%</span>
        </div>
      </div>

      {progress.currentFile && (
        <div className="current-file">
          <span className="file-label">Current file:</span>
          <span className="file-path" title={progress.currentFile}>
            {truncatePath(progress.currentFile)}
          </span>
        </div>
      )}

      <div className="progress-spinner">
        <div className="spinner"></div>
        <span>Processing...</span>
      </div>
    </div>
  );
}

export default ScanProgress;

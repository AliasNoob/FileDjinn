import { useState, useMemo } from "react";
import { invoke } from "@tauri-apps/api/core";
import { convertFileSrc } from "@tauri-apps/api/core";
import { useAppStore } from "../stores/appStore";
import "../styles/ReviewTable.css";

interface Summary {
  primaryFilesScanned: number;
  sourceFilesScanned: number;
  newFiles: number;
  duplicateFiles: number;
  excludedFiles: number;
  totalSizeToCopy: number;
}

interface ReviewTableProps {
  summary: Summary | null;
  onExecute: () => void;
  onBack: () => void;
}

type SortField = "source_path" | "category" | "size" | "status";
type SortDirection = "asc" | "desc";
type StatusFilter = "all" | "NEW" | "DUPLICATE";

// Image file extensions for preview
const IMAGE_EXTENSIONS = ['jpg', 'jpeg', 'png', 'gif', 'bmp', 'webp', 'tiff', 'tif', 'heic'];

function ReviewTable({ summary, onExecute, onBack }: ReviewTableProps) {
  const [sortField, setSortField] = useState<SortField>("source_path");
  const [sortDirection, setSortDirection] = useState<SortDirection>("asc");
  const [statusFilter, setStatusFilter] = useState<StatusFilter>("all");
  const [categoryFilter, setCategoryFilter] = useState<string>("all");
  const [searchQuery, setSearchQuery] = useState("");
  const [hoveredImage, setHoveredImage] = useState<string | null>(null);
  const [previewPosition, setPreviewPosition] = useState<{ x: number; y: number }>({ x: 0, y: 0 });
  
  // Get results directly from store so updates trigger re-render
  const results = useAppStore((state) => state.scanResults);
  const toggleExclusion = useAppStore((state) => state.toggleExclusion);
  const setMultipleExclusions = useAppStore((state) => state.setMultipleExclusions);

  // Debug: log results when they change
  console.log("ReviewTable results:", results.length, results.slice(0, 2).map(r => ({id: r.id, status: r.status, excluded: r.excluded})));

  // Get unique categories
  const categories = useMemo(() => {
    const cats = new Set(results.map((r) => r.category));
    return ["all", ...Array.from(cats).sort()];
  }, [results]);

  // Filter and sort results
  const filteredResults = useMemo(() => {
    let filtered = [...results];

    // Status filter (case-insensitive)
    if (statusFilter !== "all") {
      filtered = filtered.filter((r) => r.status.toUpperCase() === statusFilter);
    }

    // Category filter
    if (categoryFilter !== "all") {
      filtered = filtered.filter((r) => r.category === categoryFilter);
    }

    // Search filter
    if (searchQuery) {
      const query = searchQuery.toLowerCase();
      filtered = filtered.filter(
        (r) =>
          r.source_path.toLowerCase().includes(query) ||
          r.hash.toLowerCase().includes(query)
      );
    }

    // Sort
    filtered.sort((a, b) => {
      let comparison = 0;
      switch (sortField) {
        case "source_path":
          comparison = a.source_path.localeCompare(b.source_path);
          break;
        case "category":
          comparison = a.category.localeCompare(b.category);
          break;
        case "size":
          comparison = a.size - b.size;
          break;
        case "status":
          comparison = a.status.localeCompare(b.status);
          break;
      }
      return sortDirection === "asc" ? comparison : -comparison;
    });

    return filtered;
  }, [results, statusFilter, categoryFilter, searchQuery, sortField, sortDirection]);

  const handleSort = (field: SortField) => {
    if (field === sortField) {
      setSortDirection(sortDirection === "asc" ? "desc" : "asc");
    } else {
      setSortField(field);
      setSortDirection("asc");
    }
  };

  const handleToggleExclusion = (id: number, currentExcluded: boolean) => {
    console.log("Toggle clicked:", id, "currentExcluded:", currentExcluded);
    // Update local state immediately (optimistic update)
    toggleExclusion(id);
    
    // Then update backend
    invoke("toggle_file_exclusion", { id, excluded: !currentExcluded })
      .catch((err) => {
        console.error("Failed to toggle exclusion:", err);
        // Revert on error
        toggleExclusion(id);
      });
  };

  const formatSize = (bytes: number) => {
    if (bytes === 0) return "0 B";
    const k = 1024;
    const sizes = ["B", "KB", "MB", "GB", "TB"];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + " " + sizes[i];
  };

  const truncateHash = (hash: string) => {
    return hash.substring(0, 12) + "...";
  };

  const getFileName = (path: string) => {
    const parts = path.split(/[/\\]/);
    return parts[parts.length - 1];
  };

  const getParentFolder = (path: string) => {
    const parts = path.split(/[/\\]/);
    return parts.length > 1 ? parts[parts.length - 2] : "";
  };

  // Check if file is an image that can be previewed
  const isImageFile = (path: string): boolean => {
    const ext = path.split('.').pop()?.toLowerCase() || '';
    return IMAGE_EXTENSIONS.includes(ext);
  };

  // Convert file path to asset URL for Tauri
  const getAssetUrl = (path: string): string => {
    // Use Tauri's convertFileSrc to load local files securely
    return convertFileSrc(path);
  };

  // Handle mouse enter for image preview
  const handleImageHover = (path: string, event: React.MouseEvent) => {
    if (isImageFile(path)) {
      setHoveredImage(path);
      setPreviewPosition({ x: event.clientX, y: event.clientY });
    }
  };

  // Handle mouse leave
  const handleImageLeave = () => {
    setHoveredImage(null);
  };

  // Handle mouse move to update preview position
  const handleMouseMove = (event: React.MouseEvent) => {
    if (hoveredImage) {
      setPreviewPosition({ x: event.clientX, y: event.clientY });
    }
  };

  // Get new files from filtered results (for select all/none)
  const newFilesInFilter = useMemo(() => 
    filteredResults.filter((r) => r.status.toUpperCase() === "NEW"),
    [filteredResults]
  );

  // Check if all new files in filter are selected (not excluded)
  const allSelected = useMemo(() => 
    newFilesInFilter.length > 0 && newFilesInFilter.every((r) => !r.excluded),
    [newFilesInFilter]
  );

  // Check if some (but not all) new files are selected
  const someSelected = useMemo(() => 
    newFilesInFilter.some((r) => !r.excluded) && !allSelected,
    [newFilesInFilter, allSelected]
  );

  // Handle select all / none
  const handleSelectAll = () => {
    const shouldExclude = allSelected; // If all selected, we're deselecting
    const idsToUpdate = newFilesInFilter.map((r) => r.id);
    
    // Update frontend state immediately (optimistic)
    setMultipleExclusions(idsToUpdate, shouldExclude);
    
    // Update backend
    invoke("set_multiple_exclusions", { 
      ids: idsToUpdate, 
      excluded: shouldExclude 
    }).catch((err) => {
      console.error("Failed to update selections:", err);
      // Revert on error
      setMultipleExclusions(idsToUpdate, !shouldExclude);
    });
  };

  // Calculate stats for filtered results
  const newFilesCount = filteredResults.filter(
    (r) => r.status.toUpperCase() === "NEW" && !r.excluded
  ).length;
  const totalSizeToCopy = filteredResults
    .filter((r) => r.status.toUpperCase() === "NEW" && !r.excluded)
    .reduce((sum, r) => sum + r.size, 0);

  return (
    <div className="review-table">
      <div className="summary-panel">
        <h2>📊 Scan Summary</h2>
        {summary && (
          <div className="summary-stats">
            <div className="stat">
              <span className="stat-value">{summary.primaryFilesScanned.toLocaleString()}</span>
              <span className="stat-label">Primary Files</span>
            </div>
            <div className="stat">
              <span className="stat-value">{summary.sourceFilesScanned.toLocaleString()}</span>
              <span className="stat-label">Source Files</span>
            </div>
            <div className="stat stat-new">
              <span className="stat-value">{summary.newFiles.toLocaleString()}</span>
              <span className="stat-label">New Files</span>
            </div>
            <div className="stat stat-duplicate">
              <span className="stat-value">{summary.duplicateFiles.toLocaleString()}</span>
              <span className="stat-label">Duplicates</span>
            </div>
            <div className="stat">
              <span className="stat-value">{formatSize(summary.totalSizeToCopy)}</span>
              <span className="stat-label">To Copy</span>
            </div>
          </div>
        )}
      </div>

      <div className="filters-bar">
        <div className="filter-group">
          <label>Status:</label>
          <select
            value={statusFilter}
            onChange={(e) => setStatusFilter(e.target.value as StatusFilter)}
          >
            <option value="all">All</option>
            <option value="NEW">New Only</option>
            <option value="DUPLICATE">Duplicates Only</option>
          </select>
        </div>

        <div className="filter-group">
          <label>Category:</label>
          <select
            value={categoryFilter}
            onChange={(e) => setCategoryFilter(e.target.value)}
          >
            {categories.map((cat) => (
              <option key={cat} value={cat}>
                {cat === "all" ? "All Categories" : cat}
              </option>
            ))}
          </select>
        </div>

        <div className="filter-group search">
          <label>Search:</label>
          <input
            type="text"
            placeholder="Search by path or hash..."
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
          />
        </div>

        <div className="filter-results">
          Showing {filteredResults.length.toLocaleString()} of{" "}
          {results.length.toLocaleString()} files
        </div>
      </div>

      <div className="table-container">
        <table className="results-table">
          <thead>
            <tr>
              <th className="col-include">
                <div className="select-all-container">
                  <input
                    type="checkbox"
                    checked={allSelected}
                    ref={(el) => {
                      if (el) el.indeterminate = someSelected;
                    }}
                    onChange={handleSelectAll}
                    title={allSelected ? "Deselect all" : "Select all"}
                    disabled={newFilesInFilter.length === 0}
                  />
                  <span className="select-label">All</span>
                </div>
              </th>
              <th
                className="col-folder sortable"
                onClick={() => handleSort("source_path")}
              >
                Source Folder
                {sortField === "source_path" && (
                  <span className="sort-indicator">
                    {sortDirection === "asc" ? "▲" : "▼"}
                  </span>
                )}
              </th>
              <th className="col-file">File Name</th>
              <th
                className="col-category sortable"
                onClick={() => handleSort("category")}
              >
                Category
                {sortField === "category" && (
                  <span className="sort-indicator">
                    {sortDirection === "asc" ? "▲" : "▼"}
                  </span>
                )}
              </th>
              <th
                className="col-size sortable"
                onClick={() => handleSort("size")}
              >
                Size
                {sortField === "size" && (
                  <span className="sort-indicator">
                    {sortDirection === "asc" ? "▲" : "▼"}
                  </span>
                )}
              </th>
              <th className="col-hash">Hash</th>
              <th
                className="col-status sortable"
                onClick={() => handleSort("status")}
              >
                Status
                {sortField === "status" && (
                  <span className="sort-indicator">
                    {sortDirection === "asc" ? "▲" : "▼"}
                  </span>
                )}
              </th>
              <th className="col-dest">Destination</th>
            </tr>
          </thead>
          <tbody>
            {filteredResults.map((result) => {
              const isImage = isImageFile(result.source_path);
              const isNewFile = result.status.toUpperCase() === "NEW";
              return (
                <tr
                  key={result.id}
                  className={`${result.status.toLowerCase()} ${
                    result.excluded ? "excluded" : ""
                  }`}
                >
                  <td className="col-include">
                    {isNewFile ? (
                      <label className="checkbox-label">
                        <input
                          type="checkbox"
                          checked={!result.excluded}
                          onChange={(e) => {
                            console.log("Checkbox onChange fired for id:", result.id);
                            e.stopPropagation();
                            handleToggleExclusion(result.id, result.excluded);
                          }}
                        />
                      </label>
                    ) : (
                      <span className="no-checkbox">-</span>
                    )}
                  </td>
                  <td className="col-folder" title={result.source_path}>
                    {getParentFolder(result.source_path)}
                  </td>
                  <td 
                    className={`col-file ${isImage ? 'has-preview' : ''}`} 
                    title={result.source_path}
                    onMouseEnter={(e) => handleImageHover(result.source_path, e)}
                    onMouseLeave={handleImageLeave}
                    onMouseMove={handleMouseMove}
                  >
                    {isImage && <span className="preview-icon">🖼️</span>}
                    {getFileName(result.source_path)}
                    {isImage && hoveredImage === result.source_path && (
                      <div 
                        className="image-preview-tooltip"
                        style={{
                          position: 'fixed',
                          left: previewPosition.x + 15,
                          top: previewPosition.y + 15,
                          zIndex: 1000,
                        }}
                      >
                        <img 
                          src={getAssetUrl(result.source_path)} 
                          alt={getFileName(result.source_path)}
                          onError={(e) => {
                            (e.target as HTMLImageElement).style.display = 'none';
                          }}
                        />
                      </div>
                    )}
                  </td>
                  <td className="col-category">
                    <span className={`category-badge ${result.category.toLowerCase()}`}>
                      {result.category}
                    </span>
                  </td>
                  <td className="col-size">{formatSize(result.size)}</td>
                  <td className="col-hash" title={result.hash}>
                    {truncateHash(result.hash)}
                  </td>
                  <td className="col-status">
                    <span className={`status-badge ${result.status.toLowerCase()}`}>
                      {result.status}
                    </span>
                  </td>
                  <td className="col-dest" title={result.destination_path || ""}>
                    {result.destination_path
                      ? getFileName(result.destination_path)
                      : "-"}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>

      <div className="action-bar">
        <button className="btn btn-secondary" onClick={onBack}>
          ← Back
        </button>
        <div className="action-summary">
          <strong>{newFilesCount.toLocaleString()}</strong> files to copy (
          {formatSize(totalSizeToCopy)})
        </div>
        <button
          className="btn btn-primary btn-large"
          onClick={onExecute}
          disabled={newFilesCount === 0}
        >
          Execute Copy →
        </button>
      </div>
    </div>
  );
}

export default ReviewTable;

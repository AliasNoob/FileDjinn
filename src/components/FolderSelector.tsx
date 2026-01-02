import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { useAppStore } from "../stores/appStore";
import "../styles/FolderSelector.css";

function FolderSelector() {
  const {
    primaryFolder,
    setPrimaryFolder,
    sourceFolders,
    addSourceFolder,
    removeSourceFolder,
  } = useAppStore();
  
  const [error, setError] = useState<string | null>(null);

  const selectPrimaryFolder = async () => {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: "Select Primary Library Folder",
      });
      
      if (selected && typeof selected === "string") {
        await invoke("select_primary_folder", { path: selected });
        setPrimaryFolder(selected);
        setError(null);
      }
    } catch (err) {
      setError(`Failed to select primary folder: ${err}`);
    }
  };

  const selectSourceFolder = async () => {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: "Select Source Folder",
      });
      
      if (selected && typeof selected === "string") {
        await invoke("add_source_folder", { path: selected });
        addSourceFolder(selected);
        setError(null);
      }
    } catch (err) {
      setError(`Failed to add source folder: ${err}`);
    }
  };

  const handleRemoveSource = async (index: number) => {
    try {
      await invoke("remove_source_folder", { index });
      removeSourceFolder(index);
    } catch (err) {
      setError(`Failed to remove folder: ${err}`);
    }
  };

  return (
    <div className="folder-selector">
      <section className="folder-section">
        <h2>📁 Primary Library</h2>
        <p className="description">
          This is your main library where all unique files will be organized.
          Files from source folders will be copied here.
        </p>
        
        <div className="folder-input">
          {primaryFolder ? (
            <div className="selected-folder">
              <span className="folder-path">{primaryFolder}</span>
              <button
                className="btn btn-secondary btn-small"
                onClick={selectPrimaryFolder}
              >
                Change
              </button>
            </div>
          ) : (
            <button className="btn btn-primary" onClick={selectPrimaryFolder}>
              Select Primary Folder
            </button>
          )}
        </div>
      </section>

      <section className="folder-section">
        <h2>📂 Source Folders</h2>
        <p className="description">
          Select one or more folders to scan for files. Duplicates will be
          identified and only unique files will be copied to the primary library.
        </p>
        
        <div className="source-list">
          {sourceFolders.length === 0 ? (
            <p className="empty-message">No source folders selected yet.</p>
          ) : (
            <ul className="folder-list">
              {sourceFolders.map((folder, index) => (
                <li key={index} className="folder-item">
                  <span className="folder-path">{folder}</span>
                  <button
                    className="btn btn-danger btn-small"
                    onClick={() => handleRemoveSource(index)}
                  >
                    Remove
                  </button>
                </li>
              ))}
            </ul>
          )}
          
          <button className="btn btn-secondary" onClick={selectSourceFolder}>
            + Add Source Folder
          </button>
        </div>
      </section>

      {error && (
        <div className="error-message">
          <span className="error-icon">⚠️</span>
          {error}
        </div>
      )}
    </div>
  );
}

export default FolderSelector;

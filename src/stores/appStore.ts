import { create } from "zustand";

interface Progress {
  phase: string;
  current: number;
  total: number;
  currentFile: string | null;
}

interface Summary {
  primaryFilesScanned: number;
  sourceFilesScanned: number;
  newFiles: number;
  duplicateFiles: number;
  excludedFiles: number;
  totalSizeToCopy: number;
}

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

interface AppState {
  // Folder selections
  primaryFolder: string | null;
  sourceFolders: string[];
  
  // Scan state
  scanResults: ScanResult[];
  summary: Summary | null;
  progress: Progress;
  
  // Copy state
  copyResults: CopyResult[];
  
  // Settings
  settings: Settings | null;
  
  // Actions
  setPrimaryFolder: (folder: string | null) => void;
  setSourceFolders: (folders: string[]) => void;
  addSourceFolder: (folder: string) => void;
  removeSourceFolder: (index: number) => void;
  setScanResults: (results: ScanResult[]) => void;
  setSummary: (summary: Summary | null) => void;
  setProgress: (progress: Progress) => void;
  setCopyResults: (results: CopyResult[]) => void;
  setSettings: (settings: Settings) => void;
  toggleExclusion: (id: number) => void;
  setMultipleExclusions: (ids: number[], excluded: boolean) => void;
}

export const useAppStore = create<AppState>((set) => ({
  // Initial state
  primaryFolder: null,
  sourceFolders: [],
  scanResults: [],
  summary: null,
  progress: {
    phase: "Idle",
    current: 0,
    total: 0,
    currentFile: null,
  },
  copyResults: [],
  settings: null,
  
  // Actions
  setPrimaryFolder: (folder) => set({ primaryFolder: folder }),
  
  setSourceFolders: (folders) => set({ sourceFolders: folders }),
  
  addSourceFolder: (folder) =>
    set((state) => ({
      sourceFolders: [...state.sourceFolders, folder],
    })),
  
  removeSourceFolder: (index) =>
    set((state) => ({
      sourceFolders: state.sourceFolders.filter((_, i) => i !== index),
    })),
  
  setScanResults: (results) => set({ scanResults: results }),
  
  setSummary: (summary) => set({ summary }),
  
  setProgress: (progress) => set({ progress }),
  
  setCopyResults: (results) => set({ copyResults: results }),
  
  setSettings: (settings) => set({ settings }),
  
  toggleExclusion: (id) =>
    set((state) => {
      const newResults = state.scanResults.map((r) =>
        r.id === id ? { ...r, excluded: !r.excluded } : r
      );
      console.log("toggleExclusion called, id:", id, "new results:", newResults.find(r => r.id === id));
      return { scanResults: newResults };
    }),

  setMultipleExclusions: (ids, excluded) =>
    set((state) => {
      const newResults = state.scanResults.map((r) =>
        ids.includes(r.id) ? { ...r, excluded } : r
      );
      console.log("setMultipleExclusions called, ids:", ids, "excluded:", excluded);
      return { scanResults: newResults };
    }),
}));

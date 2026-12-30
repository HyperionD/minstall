// Diagnostic output stays in English across UI language changes.
export const activity = {
  selected: (file: string) => `Selected file: ${file}`,
  progress: (sent: number, total: number) => `Progress: ${sent} / ${total} bytes`,
  scanned: (count: number) => `Scan complete. Matching devices: ${count}`,
  connectedTo: (address: string) => `Connected to ${address} (SPP RFCOMM)`,
  authenticated: "Authentication successful",
  saved: "Key saved to secure system storage",
  storageLog: (used: string, total: string) => `Storage: ${used} used out of ${total}`,
  storageFailed: (error: unknown) => `Storage query failed: ${error}`,
  confirmed: (label: string) => `${label} installed. The band confirmed installation.`,
  transferredLog: (label: string) => `${label} transferred. Check the band to confirm installation.`,
};

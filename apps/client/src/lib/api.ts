import { invoke, isTauri } from "@tauri-apps/api/core";

export interface HealthResponse {
  status: string;
  platform: string;
}

export async function getHealth(): Promise<HealthResponse> {
  if (isTauri()) {
    return invoke<HealthResponse>("health");
  }

  const response = await fetch("/api/health", { headers: { Accept: "application/json" } });
  if (!response.ok) {
    throw new Error(`Health endpoint returned HTTP ${response.status}`);
  }
  return response.json() as Promise<HealthResponse>;
}

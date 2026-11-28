import { invoke, isTauri } from "@tauri-apps/api/core";

export interface HealthResponse {
  status: string;
  platform: string;
}

export interface Note {
  id: number;
  title: string;
  body: string;
  createdAt: number;
  updatedAt: number;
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

async function apiRequest<T>(path: string, init?: RequestInit): Promise<T> {
  const headers = new Headers(init?.headers);
  headers.set("Accept", "application/json");
  if (init?.body) {
    headers.set("Content-Type", "application/json");
  }
  const response = await fetch(path, { ...init, headers });
  if (!response.ok) {
    const payload = (await response.json().catch(() => null)) as { error?: string } | null;
    throw new Error(payload?.error ?? `Request failed with HTTP ${response.status}`);
  }
  return response.json() as Promise<T>;
}

export async function listNotes(): Promise<Note[]> {
  if (isTauri()) {
    return invoke<Note[]>("notes_list");
  }
  return apiRequest<Note[]>("/api/notes");
}

export async function createNote(title: string, body: string): Promise<Note> {
  if (isTauri()) {
    return invoke<Note>("notes_create", { request: { title, body } });
  }
  return apiRequest<Note>("/api/notes", {
    method: "POST",
    body: JSON.stringify({ title, body }),
  });
}

export async function updateNote(id: number, title: string, body: string): Promise<Note> {
  if (isTauri()) {
    return invoke<Note>("notes_update", { id, request: { title, body } });
  }
  return apiRequest<Note>(`/api/notes/${id}`, {
    method: "PUT",
    body: JSON.stringify({ title, body }),
  });
}

export async function deleteNote(id: number): Promise<void> {
  if (isTauri()) {
    await invoke<boolean>("notes_delete", { id });
    return;
  }
  const response = await fetch(`/api/notes/${id}`, { method: "DELETE" });
  if (!response.ok && response.status !== 404) {
    throw new Error(`Delete failed with HTTP ${response.status}`);
  }
}

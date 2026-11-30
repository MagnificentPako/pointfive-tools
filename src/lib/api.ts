import { invoke } from "@tauri-apps/api/core";

export type Tool = "stash";
export type RunMode = "once" | "continuous";
export type CredentialKind = "poe_session" | "session";
export type LogLevel = "info" | "warning" | "error";

export type Status =
  | { state: "running" }
  | { state: "waiting"; next_run_at: number }
  | { state: "finished" }
  | { state: "stopped" }
  | { state: "failed"; error: string; credential: CredentialKind | null };

export interface StashProgress {
  percent: number | null;
  current_time: number;
  rate_limit: string;
  uploaded_entries: number;
}

export type ToolEvent =
  | { type: "status"; status: Status }
  | { type: "log"; level: LogLevel; message: string; time: number }
  | ({ type: "progress" } & StashProgress);

export interface ToolEventEnvelope {
  tool: Tool;
  event: ToolEvent;
}

export interface CredentialStatus {
  poe_session: boolean;
  session: boolean;
  plaintext_path: string | null;
}

export const credentialStatus = () =>
  invoke<CredentialStatus>("credential_status");

export const saveCredential = (kind: CredentialKind, value: string) =>
  invoke<void>("save_credential", { kind, value });

export const signIn = () => invoke<void>("sign_in");

export const startTool = (tool: Tool, mode: RunMode) =>
  invoke<void>("start_tool", { tool, mode });

export const stopTool = (tool: Tool) => invoke<void>("stop_tool", { tool });

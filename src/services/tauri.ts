import { invoke } from "@tauri-apps/api/core";

export const generateKeys = (path: string) =>
  invoke("generate_keys", { path });

export const generateBatch = (input: any) =>
  invoke("generate_batch", { input });

export const revertBatch = (batchId: string) =>
  invoke("revert_batch", { batchId });
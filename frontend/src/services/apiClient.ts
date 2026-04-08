import type { PresignRequest, PresignResponse } from "../types";

const API_BASE = import.meta.env.VITE_API_BASE_URL || "http://localhost:3000";

export async function presignUpload(payload: PresignRequest): Promise<PresignResponse> {
  const response = await fetch(`${API_BASE}/api/upload/presign`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(payload)
  });

  if (!response.ok) {
    const text = await response.text();
    throw new Error(`Presign failed: ${text}`);
  }

  return (await response.json()) as PresignResponse;
}

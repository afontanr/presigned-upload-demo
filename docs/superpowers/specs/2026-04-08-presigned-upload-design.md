# Presigned Upload MVP Design

## Context and Goal

Build a new project from scratch that allows users to upload files directly to S3-compatible storage without passing file bytes through the backend. The backend only generates presigned upload URLs and metadata. The system must be fully configurable and runnable locally using MinIO.

## Scope

In scope for MVP:

- Backend in Rust with Axum.
- Frontend in React + Vite + TypeScript.
- Direct upload flow using presigned `PUT` URL.
- Local environment with MinIO (S3-compatible).
- Configurable behavior through environment variables.
- Basic UX for selecting and uploading one file with progress and clear status.

Out of scope for MVP:

- File download or preview UI.
- Multi-file uploads.
- Authentication/authorization.
- Background processing after upload.

## Architecture

### High-level Flow

1. User selects a file in the frontend.
2. Frontend requests a presigned upload URL from backend (`POST /api/upload/presign`).
3. Backend validates request, generates safe object key, and returns presigned URL plus metadata.
4. Frontend uploads the file directly to MinIO/S3 using HTTP `PUT`.
5. Frontend displays success/failure and object key.

### Components

#### Frontend (`frontend/`)

- `UploadCard`: main upload panel and state container.
- `FilePicker`: file input and selected file display.
- `UploadProgress`: progress indicator during upload.
- `UploadResult`: success/error status summary.
- `apiClient.presign(...)`: calls backend for presigned data.
- `s3Uploader.uploadWithPut(...)`: performs direct `PUT` upload with progress callback.

#### Backend (`backend/`)

- `config`: environment variable loading and validation.
- `storage`: S3-compatible client initialization and presign operations.
- `upload_service`: upload business logic (validation, key generation, TTL handling).
- `http`: Axum routes, handlers, request/response DTOs, error mapping.
- `main`: app startup, router setup, and graceful shutdown.

#### Local Infrastructure (`infra/`)

- `docker-compose.yml` includes:
  - `minio`
  - `backend`
  - `frontend`
- Optional MinIO init step for bucket creation.

## API Design

### Endpoint

`POST /api/upload/presign`

### Request Body

```json
{
  "filename": "example.pdf",
  "content_type": "application/pdf",
  "size_bytes": 123456
}
```

`size_bytes` is optional in MVP but accepted to support basic validation and future policy evolution.

### Response Body

```json
{
  "upload_url": "https://...presigned...",
  "object_key": "uploads/2026/04/uuid-example.pdf",
  "expires_in": 300,
  "method": "PUT",
  "required_headers": {
    "Content-Type": "application/pdf"
  }
}
```

### Error Response Shape

```json
{
  "code": "INVALID_CONTENT_TYPE",
  "message": "Content type is not allowed"
}
```

## Object Key Strategy

The backend is the source of truth for object keys. The client never sends final key paths.

Proposed key format:

`uploads/YYYY/MM/{uuid}-{sanitized_filename}`

Rules:

- Use UUID to avoid collisions.
- Sanitize filename (remove/replace unsafe characters).
- Keep extension when possible.
- Do not allow path traversal semantics from user input.

## Configuration

Environment variables:

- `S3_ENDPOINT` (example: `http://minio:9000`)
- `S3_REGION` (example: `us-east-1`)
- `S3_ACCESS_KEY`
- `S3_SECRET_KEY`
- `S3_BUCKET`
- `PRESIGN_TTL_SECONDS` (default target: `300`)
- `MAX_FILE_SIZE_BYTES`
- `ALLOWED_MIME_TYPES` (comma-separated list)
- `BACKEND_PORT`
- `FRONTEND_PORT`

All variables are documented in `.env.example`.

## Validation and Error Handling

### Backend Validation

- Reject empty or malformed filename.
- Reject content types not in allow-list.
- Optionally reject oversized files when `size_bytes` exceeds configured max.
- Return deterministic error codes for UI mapping.

### Upload Failure Handling in Frontend

Differentiate:

- Presign request failures (API error).
- Direct upload failures (`PUT` to MinIO/S3).

UX behavior:

- Show explicit error message by stage.
- Offer retry action.
- Reset flow cleanly for a new file selection.

## Frontend UX (Simple and Polished)

Single-page upload card with:

- App title and short description.
- Drag/select file input.
- Primary action button: "Generate URL and Upload".
- Progress bar and percentage while uploading.
- Success state with object key.
- Error state with actionable message and retry.

Design intent:

- Minimal visual noise.
- Clear status transitions.
- Mobile-friendly but primarily desktop MVP.

## Testing Strategy

### Backend

- Unit tests:
  - Filename sanitization.
  - Object key generation.
  - Validation rules for mime/size.
- Integration tests:
  - `POST /api/upload/presign` happy path.
  - Validation failure cases.
  - Storage error mapping to HTTP status and error code.

### Frontend

- Unit/component tests:
  - State transitions: `idle -> presigning -> uploading -> success/error`.
  - Error rendering by stage.
- Service tests:
  - `presign` API client behavior.
  - Upload helper progress and failure handling (mocked network).

### Manual E2E Local Check

1. Start stack with `docker compose up`.
2. Open frontend and upload a file.
3. Confirm success in UI.
4. Verify object presence in MinIO bucket.

## Local Runtime and Developer Experience

The project should run with a single command from root:

- `docker compose up --build`

Optional local-dev split mode:

- Run MinIO via Docker.
- Run backend and frontend directly for faster iteration.

`README.md` includes:

- prerequisites
- environment setup
- start commands
- troubleshooting for MinIO endpoint/credentials/CORS.

## Security Notes (MVP)

- Presigned URL TTL is short (default 5 minutes).
- Backend controls object key generation.
- No long-lived credentials in browser.
- MIME allow-list is enforced server-side.
- Size checks are advisory for MVP; stronger controls can be added in a future iteration (policy-based uploads).

## Future Enhancements (Not in MVP)

- Presigned `POST` with upload policy constraints.
- Multi-file and parallel uploads.
- Upload metadata persistence in database.
- Download links and preview support.
- Authenticated uploads and per-user key namespace.

## Implementation Readiness

This scope is intentionally narrow and suitable for one implementation plan and one initial milestone. It avoids unrelated refactors and prioritizes a reliable direct-upload baseline.
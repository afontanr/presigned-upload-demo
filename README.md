# Presigned Upload Demo

Simple demo project to upload files directly from the browser to S3-compatible storage (MinIO locally) using backend-generated presigned URLs.

## Prerequisites

- Docker and Docker Compose
- Rust toolchain (for backend local run)
- Node.js 20+ and npm (for frontend local run)

## Setup

1. Copy `.env.example` to `.env`.
2. Adjust values if needed for your local environment.

## Run Locally

Detailed commands will be completed as implementation lands:

- Docker full stack: `docker compose -f infra/docker-compose.yml up --build`
- Backend only: `cd backend && cargo run`
- Frontend only: `cd frontend && npm install && npm run dev`

## Tests

- Backend: `cd backend && cargo test`
- Frontend: `cd frontend && npm test -- --run`

## Troubleshooting

- Verify MinIO endpoint and credentials.
- Ensure backend CORS allows frontend origin.
- Ensure `Content-Type` used for PUT matches the presigned request.
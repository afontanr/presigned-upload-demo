import { type ReactNode, useMemo } from "react";

type Props = {
  file: File | null;
  stage: "idle" | "presigning" | "uploading" | "success" | "error";
  progress: number;
  objectKey: string | null;
  error: string | null;
  onPick: (file: File | null) => void;
  onSubmit: () => void;
  onReset: () => void;
  progressNode?: ReactNode;
};

export function UploadCard(props: Props) {
  const buttonLabel = useMemo(() => {
    if (props.stage === "presigning") return "Generating URL...";
    if (props.stage === "uploading") return "Uploading...";
    return "Generate URL and Upload";
  }, [props.stage]);

  return (
    <div
      style={{
        maxWidth: 520,
        margin: "48px auto",
        padding: 24,
        borderRadius: 12,
        border: "1px solid #e5e7eb",
        fontFamily: "Inter, system-ui, sans-serif"
      }}
    >
      <h1 style={{ marginTop: 0, marginBottom: 8 }}>Direct Upload Demo</h1>
      <p style={{ marginTop: 0, color: "#4b5563" }}>
        Upload directly to S3-compatible storage using a backend-generated presigned URL.
      </p>

      <input
        type="file"
        onChange={(event) => props.onPick(event.target.files?.[0] || null)}
        disabled={props.stage === "presigning" || props.stage === "uploading"}
      />

      {props.file && <p style={{ marginTop: 8 }}>Selected: {props.file.name}</p>}

      <button
        onClick={props.onSubmit}
        disabled={!props.file || props.stage === "presigning" || props.stage === "uploading"}
        style={{ marginTop: 12, padding: "10px 16px", cursor: "pointer" }}
      >
        {buttonLabel}
      </button>

      {props.progressNode}

      {props.stage === "success" && props.objectKey && (
        <p style={{ marginTop: 12, color: "#047857" }}>Upload complete. Key: {props.objectKey}</p>
      )}
      {props.stage === "error" && props.error && (
        <p style={{ marginTop: 12, color: "#b91c1c" }}>{props.error}</p>
      )}

      {(props.stage === "success" || props.stage === "error") && (
        <button onClick={props.onReset} style={{ marginTop: 8, padding: "8px 14px", cursor: "pointer" }}>
          Start Over
        </button>
      )}
    </div>
  );
}

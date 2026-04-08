import { useState } from "react";

import { UploadCard } from "./components/UploadCard";
import { UploadProgress } from "./components/UploadProgress";
import { presignUpload } from "./services/apiClient";
import { uploadWithPut } from "./services/s3Uploader";

type Stage = "idle" | "presigning" | "uploading" | "success" | "error";

export default function App() {
  const [file, setFile] = useState<File | null>(null);
  const [stage, setStage] = useState<Stage>("idle");
  const [progress, setProgress] = useState(0);
  const [objectKey, setObjectKey] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const reset = () => {
    setFile(null);
    setStage("idle");
    setProgress(0);
    setObjectKey(null);
    setError(null);
  };

  const submit = async () => {
    if (!file) return;
    setError(null);
    setObjectKey(null);
    setProgress(0);
    try {
      setStage("presigning");
      const signed = await presignUpload({
        filename: file.name,
        content_type: file.type || "application/octet-stream",
        size_bytes: file.size
      });
      setStage("uploading");
      await uploadWithPut(signed.upload_url, file, signed.required_headers, setProgress);
      setObjectKey(signed.object_key);
      setStage("success");
    } catch (err) {
      setStage("error");
      setError(err instanceof Error ? err.message : "Unknown error");
    }
  };

  return (
    <UploadCard
      file={file}
      stage={stage}
      progress={progress}
      objectKey={objectKey}
      error={error}
      onPick={setFile}
      onSubmit={submit}
      onReset={reset}
      progressNode={stage === "uploading" ? <UploadProgress progress={progress} /> : null}
    />
  );
}

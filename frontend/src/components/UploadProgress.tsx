type Props = {
  progress: number;
};

export function UploadProgress({ progress }: Props) {
  return (
    <div style={{ marginTop: 12 }}>
      <div style={{ fontSize: 14, marginBottom: 6 }}>Uploading: {progress}%</div>
      <div style={{ width: "100%", height: 10, background: "#e5e7eb", borderRadius: 999 }}>
        <div
          style={{
            width: `${progress}%`,
            height: "100%",
            background: "#2563eb",
            borderRadius: 999,
            transition: "width 180ms ease"
          }}
        />
      </div>
    </div>
  );
}

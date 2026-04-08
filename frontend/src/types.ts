export type PresignRequest = {
  filename: string;
  content_type: string;
  size_bytes?: number;
};

export type PresignResponse = {
  upload_url: string;
  object_key: string;
  expires_in: number;
  method: "PUT";
  required_headers: Record<string, string>;
};

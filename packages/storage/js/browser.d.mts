// @locdev/storage 0.1.0, https://locdev.app/docs/storage
export function uploadFile(
  file: File,
  options?: {
    /** The route that signs. Default: "/api/uploads". */
    endpoint?: string;
    headers?: Record<string, string>;
    onProgress?: (fraction: number) => void;
  },
): Promise<{ key: string; view: string }>;

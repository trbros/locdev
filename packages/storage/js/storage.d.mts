// @locdev/storage 0.1.0, https://locdev.app/docs/storage
import type { S3Client } from "@aws-sdk/client-s3";

export interface UploadFile {
  name: string;
  type: string;
  size: number;
}

export interface UploadOptions {
  /** Accepted types; "image/*" is any image. Default: images and PDF. */
  types?: string[];
  /** Default: 10 MB. */
  maxBytes?: number;
  /** Default: "uploads". */
  folder?: string;
  /** Seconds the link works. Default: 300. */
  expiresIn?: number;
}

export interface Upload {
  /** Save this in your database: it is how you find the file again. */
  key: string;
  url: string;
  method: "PUT";
  headers: Record<string, string>;
}

export class UploadError extends Error {}
/** Whether files go to LocDev's own server, on this computer. */
export function isLocal(): boolean;
export function s3(): S3Client;
export function newKey(name: string, folder?: string): string;
export function createUpload(file: UploadFile, options?: UploadOptions): Promise<Upload>;
export function fileUrl(key: string, options?: { expiresIn?: number; download?: string }): Promise<string>;
export function saveFile(key: string, body: Uint8Array | string, type?: string): Promise<string>;
export function deleteFile(key: string): Promise<void>;
export function listFiles(
  prefix?: string,
  next?: string,
): Promise<{ files: { key: string; size?: number; modified?: Date }[]; next?: string }>;
export function answerUpload(
  file: unknown,
  options: UploadOptions & { allowed: boolean },
): Promise<{ status: 200 | 400 | 403; body: (Upload & { view: string }) | { error: string } }>;
export function handleUpload(request: Request, options: UploadOptions & { allowed: boolean }): Promise<Response>;

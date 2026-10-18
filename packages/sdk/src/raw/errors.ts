import type { BridgeErrorCategory } from "./generated";

export type SdkErrorCategory = BridgeErrorCategory | "transport" | "aborted" | "malformed-response" | "release-mismatch" | "actor-mismatch";

export class SdkError extends Error {
  readonly category: SdkErrorCategory;
  readonly retryable: boolean;
  readonly status?: number;

  constructor(
    category: SdkErrorCategory,
    message: string,
    options: { readonly retryable?: boolean; readonly status?: number; readonly cause?: unknown } = {},
  ) {
    super(message, { cause: options.cause });
    this.name = "SdkError";
    this.category = category;
    this.retryable = options.retryable ?? false;
    this.status = options.status;
  }
}

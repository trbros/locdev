// @locdev/subdomains 0.1.0, https://locdev.app/docs/subdomains
import type { NextRequest, NextResponse } from "next/server";
import type { SubdomainsConfig } from "./core.mjs";
export function subdomains(
  config: SubdomainsConfig,
  response: typeof NextResponse,
): (request: NextRequest) => NextResponse;

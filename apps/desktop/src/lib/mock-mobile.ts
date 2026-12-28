// The phone's access for the mock backend.

import { QR } from "./mock-lan";
import type { MobileRequest, MobileStatus, Response } from "./protocol";

const status: MobileStatus = { enabled: false, port: 47831, error: null, pairing: null, devices: [] };

export function handleMobile(req: MobileRequest): Response {
  if (req.type === "mobile_enable") {
    status.enabled = req.enabled;
    if (!req.enabled) status.pairing = null;
  } else if (req.type === "mobile_pair") {
    const { full } = req;
    status.pairing = {
      code: "481920",
      pin: "9f3ac1d07e52",
      addresses: [
        { url: `locdev://pair/192.168.0.7/481920/9f3ac1d07e52${"0".repeat(52)}`, interface: "wlan0", qr: QR },
      ],
      expires_at: Date.now() + 5 * 60_000,
      full,
    };
    // The phone, a moment later.
    setTimeout(() => {
      if (!status.pairing) return;
      status.pairing = null;
      const now = Date.now();
      status.devices = [{ id: "a1b2c3", name: "Pixel 9", paired_at: now, last_seen: now, online: true, full }];
    }, 4000);
  } else if (req.type === "mobile_pair_cancel") {
    status.pairing = null;
  } else if (req.type === "mobile_access") {
    for (const device of status.devices) if (device.id === req.id) device.full = req.full;
  } else if (req.type === "mobile_remove") {
    status.devices = status.devices.filter((d) => d.id !== req.id);
  }
  return { type: "mobile", ...structuredClone(status) };
}

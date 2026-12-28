// The local network and READMEs for the mock backend.

import { DaemonError } from "./errors";
import type { LanRequest, LanShare, Readme, Response } from "./protocol";

/** A real code: `http://192.168.0.7:8800`. */
export const QR = [
  "1111111000001100101111111",
  "1000001010010110001000001",
  "1011101011000010101011101",
  "1011101011111111101011101",
  "1011101000110110001011101",
  "1000001001101100001000001",
  "1111111010101010101111111",
  "0000000011101000000000000",
  "1000001010010001111001110",
  "1101110111000001110011110",
  "0110001111101001001101011",
  "1101100000001001100011001",
  "1000001111111110111000001",
  "1011000011100011000000010",
  "1011011010111101010101011",
  "1000000111010000100010101",
  "1001011100110110111110100",
  "0000000011101011100010100",
  "1111111001110110101011001",
  "1000001001101000100010010",
  "1011101001101001111111101",
  "1011101001000010001101011",
  "1011101000111000010000101",
  "1000001001110001101110001",
  "1111111010001111101001001",
];

const shares = new Map<string, LanShare>();

export function handleLan(req: LanRequest): Response {
  if (req.type === "lan_start" && !shares.has(req.site)) {
    const port = 8800 + shares.size;
    shares.set(req.site, {
      site: req.site,
      port,
      addresses: [{ url: `http://192.168.0.7:${port}`, interface: "wlan0", qr: QR }],
      started_at: Date.now(),
      devices: [],
    });
    // The phone, a moment later.
    setTimeout(() => shares.get(req.site)?.devices.push({ ip: "192.168.0.23", last_seen: Date.now() }), 2500);
  }
  if (req.type === "lan_stop" && !shares.delete(req.site)) {
    throw new DaemonError("app", `${req.site} isn't open to the network`, "NOT_FOUND");
  }
  return { type: "lan_shares", shares: structuredClone([...shares.values()]), connected: true };
}

const text = `<p align="center"><a href="https://acme.example"><img src="art/logo.svg" alt="Acme Shop"></a></p>

# Acme Shop

[![Tests](https://img.shields.io/badge/tests-passing-green)](https://github.com/acme/shop/actions) The store behind **acme.example**, built with [Laravel](https://laravel.com) and Vite.

> [!NOTE]
> The queue has to run for the order e-mails to go out.

## Getting started

1. Install the dependencies
2. Copy \`.env.example\` to \`.env\`
3. Seed the catalog

\`\`\`bash
composer install && npm install
php artisan migrate --seed
\`\`\`

## What's inside

| Part     | Where                | Notes               |
| -------- | -------------------- | ------------------- |
| Catalog  | \`app/Catalog\`        | Prices and stock    |
| Checkout | \`app/Checkout\`       | Stripe, *test mode* |

- [x] Cart and checkout
- [ ] Gift cards
- See [the deploy notes](docs/deploy.md)

## Deploying

Pushing to \`main\` deploys to staging. Production is a tag.

### Rollback

Run the **Rollback** workflow with the tag to go back to.

## License

MIT &copy; Acme

## Contributing

${"Open an issue before a large change, so nobody works on the same thing twice. ".repeat(6)}`;

export const README: Record<string, Readme> = {
  "acme-shop": { file: "README.md", markdown: true, text, truncated: false },
};

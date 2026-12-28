# Social login

Google and other providers refuse `https://shop.test` as a return address, because `.test` isn't a public domain. They do take `http://localhost`. LocDev receives the sign-in there and sends it on to your site, so "Sign in with Google" works at the `.test` address, with HTTPS and cookies as usual.

## With the real provider

In **Site → Settings → social login**, or in the terminal, enter the return path your code uses:

```bash
locdev oauth /auth/google/callback --site shop
```

LocDev shows an address like `http://localhost/_locdev/callback/shop/auth/google/callback`. Use it in **both** places, because the provider compares them:

1. in the provider's console, as an authorized redirect URI;
2. in your app's redirect setting (`GOOGLE_REDIRECT_URI`, `redirectUri`…).

The browser comes back to `localhost` and LocDev forwards it to `https://shop.test/auth/google/callback`, with everything the provider sent. If the proxy uses another port, like 7080, it's part of the address.

## Without an account

LocDev also has a test provider, with three made-up people to choose from or any name and email. It needs no registration, keys or internet. Set it up in your app as an **OpenID Connect** provider:

| Setting              | Value                                                             |
| -------------------- | ----------------------------------------------------------------- |
| Issuer               | `http://localhost/_locdev/login`                                  |
| Discovery            | `http://localhost/_locdev/login/.well-known/openid-configuration` |
| Client ID and secret | any                                                               |

Its tokens are signed for real, so your library checks them as it would Google's. It's good for testing the first sign-in, a returning user and one who cancels.

## Good to know

- In production, register your public domain and leave the test provider out of the configuration.
- Only this computer reaches these addresses, and the test provider only sends people back to local sites. On a phone or through a [tunnel](/docs/tunnels), use the public address instead.
- A provider that only accepts HTTPS return addresses won't take this one.
- Tested with an official OpenID Connect library and the browser, not with a Google account.

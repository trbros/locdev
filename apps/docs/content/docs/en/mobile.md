# LocDev on your phone

LocDev Mobile, the app for Android, talks to this computer over your local network: see which projects are up, start and stop them, read logs and captured emails, and, if you allow it, edit code, run commands and update packages. Nothing goes through a server of ours.

> [!NOTE]
> LocDev Mobile is coming soon to Google Play. It needs LocDev 0.23 or newer on the computer. There is no date for the iPhone version yet.

## Pair

1. Put the computer and the phone on the same network.
2. On the computer, open **Settings → Phone**, let paired phones connect and choose **Show the code**.
3. In the app, tap to connect a computer and scan the code. To type it instead, enter the address and the six digits, and check that the phone shows the same characters as the computer.

![The code and QR code that pair a phone](screenshot:phone-pair)

```bash
locdev mobile pair            # sees, starts and stops
locdev mobile pair --full     # also edits files and runs commands
locdev mobile list
locdev mobile access ID watch # take full access back
locdev mobile remove ID
locdev mobile off             # no phone connects; pairings are kept
```

The code is good for one phone and five minutes. After that the app comes back by itself.

## What the phone may do

| Access | What it includes                                                                                                                                                    |
| ------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Normal | projects, services, logs, requests, captured emails, start, stop, restart, share on the local network                                                               |
| Full   | all of that, plus files, a terminal, databases, processes, package updates, Git, GitHub, errors in the code, service backups, the doctor, public links and webhooks |

![A paired phone and its access](screenshot:phone)

> [!WARNING]
> Full access has the same power as your terminal: whoever holds the unlocked phone can run commands on your computer. Give it only to your own phone.

You can change the access or unpair a phone at any time, and it takes effect at once. **If you lose the phone, unpair it.** Even with full access, a phone can't pair others, change the LocDev password or turn LocDev off.

## In the app

- **Demo**: before pairing, tap **See a demo** to get to know the app with made-up projects. It doesn't use the network or touch any computer, and goes away by itself when you pair yours.
- **Several computers**: pair as many as you want and change between them by the name at the top. All of them stay connected while the app is open.
- **Connection**: when LocDev or the daemon closes, the app shows right away that the computer left. When it returns, the app reconnects by itself. Quitting only the LocDev app doesn't stop the sites.
- **Terminal**: this computer's shells, in tabs: bash, zsh and fish; on Windows, PowerShell, Command Prompt, Git Bash and WSL. A terminal stays open if the connection drops.
- **Files**: the list shows each file's type, size and date, sorted by name, date or size. The path at the top goes back to any folder. Images (PNG, JPEG, GIF, WebP, BMP, ICO and SVG) open with zoom. Markdown opens ready to read, with images, tables and colored code, and the pencil switches to its text. Files the app doesn't show, such as PDF, can be sent to another app on the phone, up to 5 MB.
- **Editor**: colors for each language and framework, detected from the file's name and contents. On Android you can open the file with another installed editor. It gets the same bytes the computer has, and what you save there goes back the same way, even after you leave the page; if the computer is out of reach, it goes when the connection returns. The app says when the computer has it. If the file changed on the computer meanwhile, nothing is overwritten: your version waits in the app's editor.
- **Debug Center**: the errors of your projects, repeats together, with the request and the stack trace. Tap a line of the stack to open the file where the error is.
- **GitHub**: the repository's Actions, pull requests and issues, with the account connected on the computer. You can re-run what failed or cancel a run.
- **Service backups**: back up the data of a database or cache, or restore one. The service stops for a moment during the copy.
- **Doctor**: the same checks as `locdev doctor`: DNS, HTTPS, ports, permissions and runtimes.
- **About**: in Settings, shows the version of the phone app and those of the app, daemon and CLI on the connected computer.
- **Lock**: in Settings → Security, the app asks for your fingerprint, face or phone PIN.

## How it's protected

- LocDev listens on port 47831 only while phone access is on, and only answers private network addresses.
- The connection is encrypted, and the phone checks the computer's certificate against the fingerprint in the QR code.
- The computer keeps only a hash of each phone's key. The phone keeps the key in the system's secure storage.
- Five wrong codes cancel the pairing, and LocDev notifies you when a phone is paired.

What the app stores and sends is in [LocDev Mobile privacy](/mobile-privacy).

## If it doesn't connect

- The system's firewall may ask to allow `locdevd`, or block it silently. Allow TCP port 47831 on private networks.
- Guest networks and some routers keep devices from talking to each other. Try another network.
- The computer's address may have changed. The app looks for the computer on the same network by its certificate; if it can't find it, pair again.
- The app only finds computers by IPv4, and not over the internet or a VPN that uses public addresses.

The port is in [`config.toml`](/docs/configuration), under `[mobile]`; the app expects 47831. The connection was tested with the app's own code on a computer, not yet on physical phones.

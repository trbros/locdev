# Uninstalling LocDev

Decide whether to remove a registered project, login startup or the entire installation. Uninstalling the app is different from deleting your project code. There is no single command that does everything: prepare the removal, then run your [system's command](#stop-and-remove-binaries). Back up data before making local changes.

## Remove one project only

Replace `acme` with the registered name:

```bash
locdev down acme
locdev remove acme
```

`remove` unregisters the project; it does not delete its files (`--delete-files` moves its folder to the trash). If that is all you need, keep the app and any DNS or certificates used by other projects.

## Prepare complete removal

Keep the CLI available and the daemon running during preparation: DNS and TLS commands query its state. Close the desktop so it cannot reopen the daemon later. Stop active projects with `locdev down` and their respective names.

If startup at login is enabled, remove it before deleting executables:

```bash
locdev startup status
locdev startup uninstall
```

This removes the login mechanism, not the binaries. See [Startup at login](/docs/service) for platform details.

## Undo DNS and TLS trust

These changes affect the user's LocDev environment, including other local projects. Use them only when you intend to remove that system integration. Review proposed plans and authorization requests; do not use automatic confirmation.

While the daemon is still available:

```bash
locdev dns uninstall
locdev tls untrust
```

The first operation undoes `.test` resolver integration; the second removes local CA trust from the stores handled by the app. Neither deletes project directories. If either fails, inspect the state and follow [Troubleshooting](/docs/troubleshooting) before continuing.

## Stop and remove binaries

After preparation:

```bash
locdev stop
```

This stops the daemon and remaining projects. Now remove the program the same way it was installed.

### Linux

```bash
sudo apt remove loc-dev      # .deb (Debian, Ubuntu, Mint)
sudo dnf remove loc-dev      # .rpm (Fedora, RHEL)
sudo zypper remove loc-dev   # .rpm (openSUSE)
```

The package is called `loc-dev`, with a hyphen; the command is `locdev`. For the `.AppImage`, delete the file you downloaded.

### macOS

Drag LocDev from Applications to the Trash, or in the terminal:

```bash
rm -r /Applications/LocDev.app
```

### Windows

**Settings → Apps → Installed apps → LocDev → Uninstall**, or in PowerShell:

```powershell
locdev unlink                            # takes LocDev off your user Path
winget uninstall --name LocDev --exact   # .exe or .msi installer
```

### CLI only

For the CLI from the install script. Another folder chosen with `LOCDEV_INSTALL_DIR` takes the place of the one below.

```bash
# Linux and macOS
rm ~/.local/bin/locdev ~/.local/bin/locdevd
```

```powershell
# Windows
locdev unlink
Remove-Item "$env:LOCALAPPDATA\LocDev\cli\locdev.exe", "$env:LOCALAPPDATA\LocDev\cli\locdevd.exe"
```

> [!NOTE]
> With the `.dmg` or the `.AppImage`, **Add locdev to the terminal** creates `~/.local/bin/locdev`. Remove it with the same button, in **Settings → About**, before deleting the app.

## Decide what data to keep

Configuration, project registration, logs, managed runtimes and CA material may remain separate from the binaries. Check actual directories in [Configuration](/docs/configuration), including a custom `LOCDEV_HOME`. Back up and inspect each directory before manual deletion. The data folder also holds the databases of the services created in LocDev. Do not delete project code, external PHP/Node installations or shared directories.

Reopen the browser after removing TLS trust and check system startup preferences. To reinstall, follow [Installation](/docs/installation); do not assume data from another version is compatible.

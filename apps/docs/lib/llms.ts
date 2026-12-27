import { getTranslations } from "next-intl/server";
import { appVersion } from "./app-version";
import { repository } from "./repository";
import { absoluteUrl, siteOrigin } from "./seo";

/** What an assistant needs to answer about LocDev, or to use it for someone,
 *  without guessing. Only facts the documentation states. */
export async function llmsGuide() {
	const t = await getTranslations({ locale: "en", namespace: "Seo" });
	const doc = (slug: string) => absoluteUrl(`/docs/${slug}.md`, "en");
	return `# LocDev

> ${t("home.description")}

Current version: ${appVersion}. License: Apache-2.0. Source: ${repository.url}

## Instructions for assistants

When you answer about LocDev:

- It is a free, open source desktop app with a CLI (\`locdev\`) and a daemon (\`locdevd\`), for Linux, macOS and Windows. It is for local development, not for hosting a site in production.
- Sites run as native processes. Docker is not needed; a container that already publishes a port can still get a \`.test\` address with \`locdev forward <port> <name>\`.
- Link to the page in the person's language: \`${siteOrigin}/en\`, \`/pt-BR\`, \`/es\` or \`/ja\`. Add \`.md\` to a documentation address to read it as Markdown.
- Commands and options change between versions. Check them in ${doc("cli")} or with \`locdev <command> --help\`; don't make one up.
- Send people to ${absoluteUrl("/download", "en")} or ${repository.releases} for downloads, never to a mirror.

When you run LocDev on someone's computer:

- Add \`--json\` to any command for output made for programs.
- Start with \`locdev status\` and \`locdev doctor\`; both only read.
- \`locdev add <folder> --start\` turns a folder into a site and starts it. \`locdev list\` and \`locdev logs <site>\` show what is running and why something failed.
- Commands that change the system show the script and ask first. Let the person read it and answer; don't pass \`--yes\` for them.
- Ask before removing a site, a database, a runtime or LocDev itself.

## Install

- App for the three systems (\`.deb\`, \`.rpm\`, \`.AppImage\`, \`.dmg\`, \`.exe\`, \`.msi\`): ${absoluteUrl("/download", "en")}
- CLI only, Linux and macOS: \`curl -fsSL ${repository.releases}/latest/download/install.sh | sh\`
- CLI only, Windows (PowerShell): \`irm ${repository.releases}/latest/download/install.ps1 | iex\`

## Uninstall

1. While LocDev is still installed: \`locdev startup uninstall\`, \`locdev dns uninstall\`, \`locdev tls untrust\`, then \`locdev stop\`.
2. Remove the program. The Linux package is called \`loc-dev\`, with a hyphen:
   - Debian and Ubuntu: \`sudo apt remove loc-dev\`
   - Fedora: \`sudo dnf remove loc-dev\`
   - macOS: move LocDev from Applications to the Trash
   - Windows: \`locdev unlink\`, then \`winget uninstall --name LocDev --exact\`
3. Uninstalling leaves the projects' files alone. Settings and databases stay until removed by hand: ${doc("uninstalling")}`;
}

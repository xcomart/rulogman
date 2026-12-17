# rulogman Privacy Policy

Effective date: December 14, 2026

rulogman is an open-source desktop application maintained by Dennis Soungjin
Park ([xcomart](https://github.com/xcomart)). This policy covers every build of
rulogman: the releases on GitHub, the packages installed through the Windows
Package Manager (winget) or the Homebrew tap, and copies built from this
repository's source.

## Summary

- **rulogman collects no information.** There is no telemetry, no usage
  statistics, no crash reporting, no advertising, no account and no sign-in.
- **Nothing is sent to the developer.** The project runs no server, and no data
  about you, your computer, your servers or your terminal sessions ever reaches
  it.
- **What rulogman saves stays on your computer**: settings and connection
  profiles in a configuration directory, passwords in the operating system's
  credential store.
- **rulogman connects only to** the SSH servers you configure and GitHub to
  check for and download updates.

## Information the developer collects

None. rulogman does not collect, transmit, sell or share personal information,
usage data, device identifiers, the commands you type or the output of your
sessions. It contains no analytics or tracking code, and no third party
processes data on the developer's behalf.

## What rulogman stores on your computer

rulogman keeps its data in one configuration directory:

| Platform | Directory |
|:---|:---|
| Windows | `%APPDATA%\aihouse\rulogman\config` |
| macOS | `~/Library/Application Support/com.aihouse.rulogman` |
| Linux | `~/.config/rulogman` (or `$XDG_CONFIG_HOME/rulogman`) |

| Entry | What it holds |
|:---|:---|
| `settings.json` | Everything in the settings dialog, and the release you chose to ignore in the update dialog |
| `profiles.json` | Saved connections: name, folder, host, port, user name, authentication method, private key path, port forwarding rules, jump hosts, followed file paths, highlight rules and session overrides |
| `dashboards.json` | Dashboards: their names, layouts and the files they follow |
| `known_hosts` | Host key fingerprints of the SSH servers you have accepted |
| `themes/`, `schemes/`, `syntaxes/` | Theme, color scheme and language definition files you add |

**Passwords are never written to these files.** What you type in a terminal
and what the server prints, the lines of followed files and the remote files
you open in the editor are held in memory only and never saved by rulogman,
except where you save or transfer a file yourself.

rulogman writes no log files. Diagnostic messages go to the standard error
stream of the process only.

## Passwords and the credential store

When **Remember password in the system keychain** or **Remember passphrase in
the system keychain** is ticked for a connection, rulogman saves that password
or key passphrase, and each jump host's, in the operating system's credential
store, under the service name `com.aihouse.rulogman`:

| Platform | Store |
|:---|:---|
| Windows | Credential Manager |
| macOS | Keychain |
| Linux | the freedesktop Secret Service (GNOME Keyring, KWallet, …) |

The operating system protects these entries with your own login. When the
option is unticked, nothing is saved and rulogman asks for the secret on every
connect. When no credential store is available, rulogman does not save secrets
at all; it never falls back to writing them to disk.

A `sudo` password you give the editor to save a file as root is used for that
save and forgotten, or, if you tick **Remember for this session**, kept in
memory only until the file is closed. It is never written to disk or logged.

rulogman stores only the *path* of a private key file and reads the key when it
connects. With SSH agent authentication the key never leaves the agent.
Importing hosts from `~/.ssh/config` reads that file, read-only, only when you
choose to import.

## Network connections

rulogman makes network connections only in these cases:

| Destination | When | What is sent |
|:---|:---|:---|
| The SSH servers and jump hosts you configure | When you connect | Your credentials, your terminal input, file transfers and the port forwarding you set up, encrypted by SSH directly between your computer and those servers |
| GitHub (`api.github.com`, `github.com` and GitHub's release download servers) | Once per launch, and when you choose **Check for updates** | A request for the latest release, identified only by the `User-Agent` header `rulogman/<version>` |
| GitHub release download servers | When you choose **Update and restart** | A request for the release file built for your platform and its published checksum |

No request carries an identifier, your settings, your connection details or
anything from your sessions. As with any request on the internet, GitHub
receives your IP address and handles it under the [GitHub General Privacy
Statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement).
The developer receives none of it.

Local shells, PowerShell, `cmd` and WSL distributions run on your own computer.
Links in the application, such as the user guide or a release page, open in
your web browser.

Package managers you install rulogman with, such as winget or Homebrew, contact
their own services under their own privacy terms.

## Retention and deletion

Everything rulogman stores stays on your computer until you delete it.

- Deleting a connection in rulogman removes it from `profiles.json` and
  removes its entries, and its jump hosts' entries, from the credential store.
- Uninstalling rulogman removes the program but deliberately keeps your
  configuration directory and credential entries, so a reinstall finds your
  connections again.
- To remove everything, delete the configuration directory listed above and
  the credential entries under the service name `com.aihouse.rulogman` (and
  `com.aihouse.logman`, if you used a release published as `logman`) —
  Credential Manager → Windows Credentials on Windows, Keychain Access on macOS,
  or your desktop's keyring manager on Linux.

Because the developer receives no data, there is nothing to request, export or
delete from the developer.

## Children

rulogman is a developer and system administration tool and is not directed at
children. It collects no information from anyone.

## Changes to this policy

Changes to this policy are published in this file, and its history is visible
in the repository. The effective date above changes with each revision.

## Contact

Questions about this policy can be asked in the project's [issue
tracker](https://github.com/xcomart/rulogman/issues).

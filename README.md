# btpcli

SAP BTP Cloud Foundry management CLI — authenticate via SSO, browse apps with an interactive TUI, and manage full app lifecycle from the terminal.

## Install (macOS)

```sh
brew install ganeshacharyaincture/btpcli/btpcli
```

Or add the tap and install:

```sh
brew tap ganeshacharyaincture/btpcli
brew install btpcli
```

## Quick start

```sh
# Authenticate
btpcli login --api https://api.cf.eu10.hana.ondemand.com

# Browse apps (interactive TUI)
btpcli apps

# Target an org/space
btpcli target -o my-org -s dev

# Push an app
btpcli push -p ./my-app -n my-app -m 512M -i 2

# Manage apps
btpcli scale my-app -i 3 -m 1G
btpcli restart my-app
btpcli logs my-app --recent
btpcli delete my-app -f

# Scriptable output
btpcli app my-app --json
```

## Commands

| Command | Description |
|---------|------------|
| `login --api <URL>` | SSO authentication |
| `whoami` | Show current user, org, space |
| `target -o <org> -s <space>` | Switch org/space |
| `apps` | Interactive TUI for apps and services |
| `app <name> [--json]` | App details |
| `services` | List service instances |
| `push -p <path> [-n <name>] [-m <mem>] [-i <instances>]` | Push application |
| `scale <name> -i <instances> [-m <mem>]` | Scale application |
| `start / stop / restart / restage <name>` | App lifecycle |
| `delete <name> [-f]` | Delete application |
| `logs <name> [--recent]` | View application logs |
| `env <name>` | Show environment variables |
| `set-env <name> <key> <value>` | Set environment variable |
| `unset-env <name> <key>` | Unset environment variable |

## TUI navigation

| Key | Action |
|-----|--------|
| `↑` `↓` `k` `j` | Navigate rows |
| `Enter` | App details |
| `Tab` `a` `s` | Switch tabs (Apps / Services) |
| `Esc` | Back from detail view |
| `q` | Quit |

## Contributing

```sh
git clone https://github.com/ganeshacharyaincture/btpcli.git
cd btpcli
cargo build
cargo run -- --help
```

## Releasing a new version

```sh
./scripts/release.sh 0.2.0
```

Upload the resulting `.tar.gz` files to the GitHub release, then update `Formula/btpcli.rb` with the SHA256 hashes.

# FasoHub MCP for Laravel Rust (`fasohub-mcp`)

> Implémentation Model Context Protocol (serveurs, outils, ressources, prompts) pour Laravel Rust — port idiomatique de `laravel/mcp`.

[![Priorité](https://img.shields.io/badge/priorit%C3%A9-P3-blue)](https://github.com/FasoHub/ecosystem)
[![Licence: MIT](https://img.shields.io/badge/licence-MIT-green.svg)](LICENSE)

## À propos

`fasohub-mcp` fait partie de l’écosystème [FasoHub](https://github.com/FasoHub/ecosystem). Il porte les fonctionnalités de `laravel/mcp` vers **Laravel Rust**.

- Dépôt Go frère : [`FasoHub/mcp-go`](https://github.com/FasoHub/mcp-go)
- Roadmap globale : [`FasoHub/ecosystem`](https://github.com/FasoHub/ecosystem)
- Suivi de parité : [`docs/parity.md`](docs/parity.md)

## Installation

```bash
cargo add fasohub-mcp
```

## Compatibilité

| `fasohub-mcp` | Laravel Rust | Référence Laravel PHP |
|---|---|---|
| `0.1.x` (en préparation) | `0.4.x` | `11.x`, `12.x` (`laravel/mcp`) |

## Développement local

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

## Contribuer & Sécurité

Consulte [CONTRIBUTING.md](CONTRIBUTING.md) et [SECURITY.md](SECURITY.md).

## Licence

Distribué sous licence [MIT](LICENSE).

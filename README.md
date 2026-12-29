# API d'authentification et CRUD en Rust

API REST construite avec **Axum**, **SQLx** et **PostgreSQL**, selon une **architecture hexagonale**.

> Projet d'apprentissage en cours de développement. L'API n'est pas encore disponible.

## Fonctionnalités prévues

- Inscription, connexion, rafraîchissement du token, déconnexion
- Mots de passe hachés avec Argon2
- Authentification par JWT
- CRUD de tâches, propres à chaque utilisateur

## Avancement

- [x] Domaine (`User`, `Task`, erreurs)
- [ ] Ports
- [ ] Services
- [ ] Persistance, sécurité et migrations
- [ ] HTTP et configuration

## Architecture

| Couche | Rôle |
|---|---|
| `domain` | Objets métier et erreurs |
| `application` | Cas d'usage et ports (traits) |
| `infrastructure` | Adaptateurs : HTTP, PostgreSQL, sécurité |

## Prérequis

- Rust et Cargo
- Docker

## Installation

```bash
git clone <URL_DU_DEPOT> framework_axum
cd framework_axum
```

Créer la base de données :

```bash
docker run -d --name auth-db \
  -e POSTGRES_PASSWORD=postgres \
  -e POSTGRES_DB=auth_db \
  -p 5432:5432 postgres:17
```

Créer le fichier `.env` (ne jamais le publier) :

```bash
echo "DATABASE_URL=postgres://postgres:postgres@localhost:5432/auth_db" > .env
echo "JWT_SECRET=$(openssl rand -hex 32)" >> .env
```

Ces identifiants sont réservés au développement local.

## Lancement

```bash
cargo run
```
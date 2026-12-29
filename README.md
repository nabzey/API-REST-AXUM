# Axum Framework et API d’authentification

Ce dépôt contient le crate Rust `framework_axum` et deux applications d’exemple. Le crate fournit le serveur, la configuration et les erreurs HTTP. Swagger est activé par défaut et peut être retiré avec `default-features = false`. Une architecture d’authentification complète est disponible en activant la feature `auth`.

## Utiliser comme bibliothèque

Ajouter le crate au projet, puis composer son routeur Axum :

```toml
[dependencies]
framework_axum = { path = "../framework_axum" }
axum = "0.8"
tokio = { version = "1", features = ["full"] }
```

```rust
use framework_axum::prelude::*;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let routes = Router::new().route("/hello", routing::get(|| async { "Bonjour" }));

    Framework::from_env()?.merge(routes).serve().await
}
```

`FrameworkConfig::from_env()` lit `BIND_ADDRESS` et utilise `127.0.0.1:3000` par défaut. On peut aussi créer la configuration explicitement avec `FrameworkConfig::new("127.0.0.1:3000".parse()?)`. Les routeurs et middlewares restent ceux d’Axum : le framework les assemble sans imposer de structure métier.

Pour renvoyer une erreur JSON cohérente depuis un handler, retourner `FrameworkError` :

```rust
async fn get_item() -> Result<Json<&'static str>, FrameworkError> {
    Err(FrameworkError::not_found("Élément introuvable"))
}
```

Les middlewares s’ajoutent directement au routeur Axum avec `.layer(...)` ou `.route_layer(...)`; le framework ne force pas de stratégie d’authentification.

Pour exposer la documentation générée par Utoipa :

```rust
// `ApiDoc` est un type dérivé avec `utoipa::OpenApi` dans ton application.
Framework::from_env()?.merge(routes).swagger(ApiDoc::openapi()).serve().await
```

## Exemples

L’exemple minimal démarre sans base de données :

```bash
cargo run -p hello_api_example
```

L’endpoint `GET /` renvoie un message et `GET /health` vérifie que le serveur répond.

## Fonctionnalités

- Inscription et connexion avec mots de passe hachés par Argon2
- JWT d’accès (15 minutes) et refresh tokens à usage unique (7 jours)
- Déconnexion par révocation du refresh token
- Profil utilisateur authentifié
- CRUD des tâches isolé par utilisateur
- Migrations SQL exécutées au démarrage

## Prérequis et lancement

- Rust stable
- PostgreSQL 15 ou plus récent

Créer une base PostgreSQL, puis préparer `.env` (ne jamais publier ce fichier) :

```env
DATABASE_URL=postgres://postgres:postgres@localhost:5432/auth_db
JWT_SECRET=remplacer_par_une_cle_aleatoire_d_au_moins_32_caracteres
BIND_ADDRESS=127.0.0.1:3000
```

Générer un secret local avec `openssl rand -hex 32`, puis démarrer :

```bash
cargo run -p auth_api_example
```

L’exemple dépend du crate avec `features = ["auth", "swagger"]`. Dans une application existante, l’authentification s’active avec :

```toml
framework_axum = { version = "0.1", features = ["auth"] }
```

La feature `auth` expose les modules `application`, `domain`, `config` et `infrastructure` de l’architecture de référence. Elle ajoute SQLx/PostgreSQL, Argon2, JWT et la validation. Les migrations sont disponibles via `framework_axum::infrastructure::persistence::MIGRATOR.run(&pool).await?`. Sans cette feature, le crate fournit seulement le serveur HTTP générique.

L’API écoute sur `BIND_ADDRESS` et applique les migrations automatiquement.

## Documentation Swagger

Après le démarrage, ouvrir `http://127.0.0.1:3000/swagger-ui` pour explorer et essayer les routes. Le document OpenAPI JSON est disponible sur `/api-docs/openapi.json`. Dans Swagger UI, utiliser le bouton **Authorize** et coller le JWT d’accès pour appeler les routes protégées.

## Routes

| Méthode | Route | Accès | Description |
|---|---|---|---|
| GET | `/health` | Public | Vérification du serveur |
| POST | `/auth/register` | Public | Créer un compte (`email`, `password`, 8 caractères minimum) |
| POST | `/auth/login` | Public | Obtenir les tokens |
| POST | `/auth/refresh` | Public | Renouveler les tokens (`refresh_token`) |
| POST | `/auth/logout` | Public | Révoquer le refresh token |
| GET | `/auth/me` | Bearer | Lire son profil |
| POST | `/tasks` | Bearer | Créer une tâche (`title`, `description?`) |
| GET | `/tasks` | Bearer | Lister ses tâches |
| GET | `/tasks/{id}` | Bearer | Lire une tâche |
| PUT | `/tasks/{id}` | Bearer | Remplacer titre, description et état `done` |
| DELETE | `/tasks/{id}` | Bearer | Supprimer une tâche |

Les routes Bearer attendent `Authorization: Bearer <access_token>`. Les réponses d’erreur sont au format JSON. Une tâche appartenant à un autre utilisateur n’est pas accessible.

## Architecture du workspace

- `src/framework` : config, serveur et erreurs HTTP réutilisables
- `src/application`, `src/domain`, `src/infrastructure` : architecture hexagonale de référence sous feature `auth`
- `examples/hello_api` : exemple Axum minimal
- `examples/auth_api` : démarrage concret de l’API d’authentification
- `migrations` : schéma PostgreSQL livré avec la feature `auth`

# framework_axum

Base réutilisable pour construire des API avec Axum. Le crate fournit le serveur, la configuration et les erreurs HTTP. Swagger est activé par défaut et peut être retiré avec `default-features = false`. Une architecture d’authentification PostgreSQL, Argon2 et JWT est disponible avec la feature `auth`.

## Utiliser comme bibliothèque

Ajouter le crate au projet, puis composer son routeur Axum :

```toml
[dependencies]
framework_axum = "0.1"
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

Si le port demandé est déjà utilisé, le serveur choisit automatiquement un port libre sur la même adresse IP et indique l’adresse effective dans les logs. Pour conserver une erreur `AddrInUse`, configure `FrameworkConfig::new(address).fallback_to_ephemeral(false)`.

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

L’exemple complet utilise PostgreSQL, Argon2, JWT et le CRUD des tâches :

```bash
cargo run -p auth_api_example
```

## Fonctionnalités

- Inscription et connexion avec mots de passe hachés par Argon2
- JWT d’accès (15 minutes par défaut) et refresh tokens à usage unique (7 jours par défaut)
- Limitation à 5 tentatives par email sur 15 minutes par défaut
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
ACCESS_TOKEN_TTL_SECONDS=900
REFRESH_TOKEN_TTL_SECONDS=604800
LOGIN_MAX_ATTEMPTS=5
LOGIN_WINDOW_SECONDS=900
```

Générer un secret local avec `openssl rand -hex 32`, puis démarrer :

```bash
cargo run -p auth_api_example
```

L’exemple dépend du crate avec `features = ["auth", "swagger"]`. Dans une application existante, l’authentification s’active avec :

```toml
framework_axum = { version = "0.1", features = ["auth"] }
```

La feature `auth` expose `framework_axum::auth` : services, ports, adaptateurs PostgreSQL, Argon2/JWT et routes d’authentification. Les durées et la limite de connexion sont réglables par `AuthConfig` ou par `ACCESS_TOKEN_TTL_SECONDS`, `REFRESH_TOKEN_TTL_SECONDS`, `LOGIN_MAX_ATTEMPTS` et `LOGIN_WINDOW_SECONDS`. Elle ajoute SQLx/PostgreSQL, Argon2, JWT et la validation. Les tables utilisent le préfixe `framework_axum_`, et le journal des migrations est `framework_axum_migrations`. Applique les migrations avec `framework_axum::auth::postgres::migrator().run(&pool).await?`.

`AuthService::new` utilise un limiteur en mémoire, pratique pour une seule instance. L’exemple PostgreSQL utilise `PostgresLoginAttemptRepository`, qui partage le compteur entre instances et stocke seulement une empreinte SHA-256 de l’email.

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
| POST | `/tasks` | Bearer | Créer une tâche (exemple uniquement) |
| GET | `/tasks` | Bearer | Lister ses tâches (exemple uniquement) |
| GET | `/tasks/{id}` | Bearer | Lire une tâche (exemple uniquement) |
| PUT | `/tasks/{id}` | Bearer | Modifier une tâche (exemple uniquement) |
| DELETE | `/tasks/{id}` | Bearer | Supprimer une tâche (exemple uniquement) |

Les routes Bearer attendent `Authorization: Bearer <access_token>`. Les réponses d’erreur sont au format JSON. Une tâche appartenant à un autre utilisateur n’est pas accessible.

## Architecture du workspace

- `src/framework` : config, serveur et erreurs HTTP réutilisables
- `src/auth.rs` : façade publique de la feature `auth`
- `src/application`, `src/domain`, `src/infrastructure` : implémentation interne de l’architecture hexagonale
- `examples/hello_api` : exemple Axum minimal
- `examples/auth_api` : démarrage concret de l’API d’authentification
- `examples/auth_api/src/task` : CRUD réservé à l’application exemple
- `migrations/auth` : tables namespacées fournies avec la feature `auth`

## Vérifier et tester

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo test -p framework_axum --features auth
```

Le test PostgreSQL vérifie les migrations, deux inscriptions concurrentes avec le même email et le limiteur partagé entre deux adaptateurs. Il est ignoré par défaut. Lance-le avec une base de test dédiée via `TEST_DATABASE_URL` :

```bash
TEST_DATABASE_URL=postgres://postgres:postgres@localhost:5432/auth_test \
  cargo test -p framework_axum --features auth --test postgres_auth -- --ignored
```

Le test crée puis supprime un schéma temporaire aléatoire dans cette base.

Le projet est distribué sous licence MIT ou Apache-2.0. Les textes complets sont dans `LICENSE-MIT` et `LICENSE-APACHE`.

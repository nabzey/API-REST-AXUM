Les bibliothèques Rust (cargo add)

Dépendance	À quoi elle sert	Équivalent que tu connais	Couche

axum	Créer les routes et recevoir les requêtes HTTP	Express	http

tokio	Exécuter le code asynchrone (async/await)	la boucle d'événements de Node	main

serde	Convertir les structs Rust en JSON et inversement	Jackson (Java)	dto

serde_json	Manipuler directement du JSON	JSON.parse / JSON.stringify	http

sqlx	Parler à PostgreSQL et exécuter les migrations	pg (Node)	persistence

argon2	Hacher les mots de passe	bcrypt	security

jsonwebtoken	Créer et vérifier les tokens JWT	jsonwebtoken (Node)	security

uuid	Générer des identifiants uniques	uuid (Node)	domain

chrono	Gérer les dates (création, expiration)	LocalDateTime (Java)	domain

validator	Vérifier les données reçues (email, longueur)	Bean Validation (Spring)	dto

dotenvy	Lire le fichier .env	dotenv	config

thiserror	Définir proprement tes types d'erreurs	exceptions personnalisées	domain, http

async-trait	Permettre des méthodes async dans les ports injectés (dyn Trait)	interfaces avec méthodes asynchrones	application

tracing	Écrire des logs	SLF4J (Java)	partout

tracing-subscriber	Afficher ces logs dans le terminal	Logback (Java)	main
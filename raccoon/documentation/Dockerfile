FROM rust:alpine as builder

# Installer les dépendances nécessaires
RUN apk add --no-cache openssl openssl-dev build-base

WORKDIR /app/raccoon

# Copier les fichiers de configuration
COPY ../ .

# Installer les dépendances
RUN cargo build --release -p documentation

# Lancer l'application
CMD ["cargo", "run", "-p", "documentation"]

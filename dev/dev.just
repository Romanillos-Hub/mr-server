# Local environments. In the project's justfile:  import 'dev/dev.just'

# development with hot reload (the addresses are at the top of compose.yaml)
dev:
    DEV_UID=$(id -u) DEV_GID=$(id -g) docker compose up --build

# stop the development environment (add -v to the command to wipe its data)
dev-down:
    docker compose down

# the production image locally (addresses at the top of compose.prod.yaml)
prod-local:
    docker compose -f compose.prod.yaml up --build

prod-local-down:
    docker compose -f compose.prod.yaml down -v


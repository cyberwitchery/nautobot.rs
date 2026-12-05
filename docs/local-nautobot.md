# local nautobot quickstart

this repo does not run nautobot for you. use the official nautobot-docker setup.

## setup

follow the instructions at:
https://github.com/nautobot/nautobot-docker-compose

## confirm it is running

nautobot-docker-compose serves nautobot on `http://localhost:8080`. ensure it responds and
you have a token.

the scripts, the examples and the smoke test below default to `http://localhost:8000`, where
the integration workflow publishes nautobot (`8000:8080`). either publish your container on
8000 the same way, or point them at 8080 with `NAUTOBOT_URL=http://localhost:8080`
(`fetch_schema.sh` and `regen.sh` also take the url as their first argument).

## smoke test

run the local smoke test against your instance:

```bash
NAUTOBOT_TOKEN=... NAUTOBOT_URL=http://localhost:8080 cargo test -p nautobot --test smoke_local -- --ignored
```

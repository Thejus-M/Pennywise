#!/usr/bin/env bash
# Renews pennywise's Let's Encrypt certificate (DuckDNS DNS-01) when under 30 days are left,
# keeps the DuckDNS name pointed at this PC's LAN address, and restarts pennywise after a renewal.
# Run daily by ~/.config/systemd/user/penniwise-cert-renew.timer.
set -euo pipefail
NAME=pennywise-pc
TLS="$HOME/.config/penniwise/tls"
TOKEN=$(cat "$TLS/duckdns.token")
IP=$(ip -4 route get 1.1.1.1 | awk '{for (i=1;i<NF;i++) if ($i=="src") print $(i+1)}')
curl -fsS "https://www.duckdns.org/update?domains=$NAME&token=$TOKEN&ip=$IP" >/dev/null
CRT="$TLS/le/certificates/$NAME.duckdns.org.crt"
before=$(sha256sum "$CRT" | cut -d' ' -f1)
DUCKDNS_TOKEN=$TOKEN mise x aqua:go-acme/lego@latest -- lego run --accept-tos --dns duckdns \
  --dns.resolvers 1.1.1.1:53 -d "$NAME.duckdns.org" --path "$TLS/le" --log.format text >/dev/null 2>&1 || true
# lego run renews only when due; restart only when the file changed
if [ "$(sha256sum "$CRT" | cut -d' ' -f1)" != "$before" ]; then systemctl --user restart penniwise; fi

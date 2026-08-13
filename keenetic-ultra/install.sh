#!/bin/sh
set -e
echo "=== OpenDPN: Установка на Keenetic Ultra ==="
opkg update
opkg install lua luasocket luasec luv luaposix luarocks curl jq wireguard-tools
mkdir -p /opt/etc/opendpn /opt/var/log/opendpn /opt/var/run
echo "=== Готово ==="
echo "Lua: $(lua -v 2>&1 | head -1)"

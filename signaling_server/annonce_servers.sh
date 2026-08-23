#!/bin/bash
# announce_server.sh <server_url> <server_info_json_file>
SERVER_URL=$1
INFO_FILE=$2

# Используем websocat или python для отправки WebSocket сообщения
# Пример с python:
python3 - <<EOF
import asyncio, json, sys
import websockets

async def announce():
    uri = "${SERVER_URL}"
    async with websockets.connect(uri) as websocket:
        info = json.load(open("${INFO_FILE}"))
        msg = json.dumps({"type": "server_announce", "payload": info})
        await websocket.send(msg)
        # Ждём подтверждение (если сервер его отправляет)
        response = await websocket.recv()
        print(response)

asyncio.run(announce())
EOF
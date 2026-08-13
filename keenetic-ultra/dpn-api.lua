#!/opt/bin/lua
local socket = require("socket")
local json   = require("dkjson")
local PORT   = 8080

local function handle(client)
    client:settimeout(5)
    local line = client:receive()
    if not line then client:close(); return end
    local _, path = line:match("(%u+)%s+(/[^%s]+)")
    repeat line = client:receive() until not line or line == ""
    local resp = {}
    if path == "/status" then
        local f = io.popen("wg show 2>/dev/null || echo 'WG not active'")
        resp = { status = "ok", wireguard = f:read("*a"):gsub("%s+$",""), uptime = "running" }
        f:close()
    elseif path == "/peers" then
        local f = io.open("/opt/etc/opendpn/peers.json","r")
        resp = f and json.decode(f:read("*a")) or { error = "no config" }
        if f then f:close() end
    else
        resp = { error = "not found", path = path }
    end
    local body = json.encode(resp)
    client:send("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: " .. #body .. "\r\nConnection: close\r\n\r\n" .. body)
    client:close()
end

print("OpenDPN API on port " .. PORT)
local srv = socket.bind("0.0.0.0", PORT)
srv:setoption("reuseaddr", true)
while true do handle(srv:accept()) end

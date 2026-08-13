#!/opt/bin/lua
local socket = require("socket")
local json   = require("dkjson")

local CONFIG = {
    config_file   = "/opt/etc/opendpn/peers.json",
    check_interval = 30,
    log_file       = "/opt/var/log/opendpn/dpn.log",
}

local function log(level, msg)
    local ts = os.date("%Y-%m-%d %H:%M:%S")
    local line = string.format("[%s] [%s] %s", ts, level, msg)
    print(line)
    local f = io.open(CONFIG.log_file, "a")
    if f then f:write(line .. "\n"); f:close() end
end

local Monitor = {}
function Monitor.ping_peer(host, port)
    local t0 = socket.gettime()
    local sock = socket.tcp()
    sock:settimeout(2)
    local ok = sock:connect(host, port or 51820)
    local rtt = ok and (socket.gettime() - t0) * 1000 or nil
    if ok then sock:close() end
    return ok, rtt
end

local function main_loop()
    log("INFO", "OpenDPN Controller запущен")
    local f = io.open(CONFIG.config_file, "r")
    if not f then log("ERROR", "Конфиг не найден"); return end
    local cfg = json.decode(f:read("*a")) or {}
    f:close()
    while true do
        for _, peer in ipairs(cfg.peers or {}) do
            local ok, rtt = Monitor.ping_peer(peer.host, peer.port)
            if ok then
                peer.status = "online"; peer.rtt = math.floor(rtt)
                log("OK", peer.name .. " RTT=" .. peer.rtt .. "ms")
            else
                peer.status = "offline"
                log("WARN", peer.name .. " OFFLINE")
            end
        end
        socket.sleep(CONFIG.check_interval)
    end
end

pcall(main_loop)

#!/opt/bin/lua
local function exec(cmd)
    local h = io.popen(cmd .. " 2>&1")
    local r = h:read("*a")
    h:close()
    return r:gsub("%s+$", "")
end
print("=== OpenDPN: Генерация ключей WireGuard ===")
if exec("which wg") == "" then print("ERROR: установите wireguard-tools"); os.exit(1) end
local priv = exec("wg genkey")
local pub  = exec("echo '" .. priv .. "' | wg pubkey")
print("\nПриватный ключ (секрет!):\n" .. priv)
print("\nПубличный ключ (передайте пиру):\n" .. pub)

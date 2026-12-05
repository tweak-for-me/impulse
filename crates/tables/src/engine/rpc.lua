-- Impulse drives this hidden CE: it dials Impulse's 127.0.0.1 port, says the token, then answers one JSON line per
-- request line. Impulse owns the listener; CE opens no port.
local json = require("json")
local port, token = tonumber(os.getenv("IMPULSE_CE_PORT")), os.getenv("IMPULSE_CE_TOKEN")
if not (port and token) then return end

-- json writes an empty table as an object: an empty list is left out.
local function list(items)
  if #items > 0 then return items end
end

local function hotkeys(m)
  local out = {}
  for i = 0, m.HotkeyCount - 1 do
    local h = m.Hotkey[i]
    out[#out + 1] = { id = h.ID, action = h.Action, keys = list(h.Keys), value = h.Value, name = h.Description }
  end
  return list(out)
end

local function choices(m)
  local out = {}
  for i = 0, m.DropDownCount - 1 do
    out[#out + 1] = { value = m.DropDownValue[i], name = m.DropDownDescription[i] }
  end
  return list(out)
end

local function record(m)
  local parent = m.Parent
  return {
    id = m.ID, name = m.Description, parent = parent and parent.ID, kind = m.VarType, group = m.IsGroupHeader,
    options = m.Options, lua = (m.Script or ""):lower():find("{$lua}", 1, true) ~= nil,
    hex = m.ShowAsHex, signed = m.ShowAsSigned, choices = choices(m), hotkeys = hotkeys(m),
  }
end

-- A table Impulse stripped of its Lua: its records, then its hotkeys dropped, since Impulse's fire instead.
local function load(path)
  -- loadFromFile on a missing file throws a Pascal exception, which skips pcall and breaks this thread. Lua's io is no
  -- way around it: it cannot open a path outside the ANSI code page.
  if not fileExists(path) then error("no table at " .. path) end
  local stream = createMemoryStream()
  stream.loadFromFile(path)
  stream.Position = 0
  local loaded, why = loadTable(stream, false, true)
  stream.destroy()
  local al, records = getAddressList(), {}
  for i = 0, al.Count - 1 do records[#records + 1] = record(al.getMemoryRecord(i)) end
  -- A failed load may leave part of the table: its hotkeys go too.
  for i = 0, al.Count - 1 do
    local m = al.getMemoryRecord(i)
    for _ = 1, m.HotkeyCount do m.Hotkey[0].destroy() end
  end
  if loaded == false then error(why or "the table did not load") end
  return { records = list(records) }
end

local function handle(line)
  local decoded, request = pcall(json.decode, line)
  if not (decoded and type(request) == "table" and request.op == "load") then return { err = "bad request" } end
  -- An error escaping synchronize leaves this thread waiting forever.
  local synced, done, result = pcall(synchronize, function() return pcall(load, request.path) end)
  if not (synced and done) then return { err = tostring(synced and result or done) } end
  return { result = result }
end

createThread(function()
  local link = connectToTCPServer("127.0.0.1", port)
  if not link then return end
  link.writeString(json.encode({ hello = token }) .. "\n")
  local pending = ""
  while true do
    local bytes = link.readBytesMin(1)
    if bytes == nil then break end
    pending = pending .. byteTableToString(bytes)
    for line in pending:gmatch("[^\n]*\n") do link.writeString(json.encode(handle(line)) .. "\n") end
    pending = pending:match("([^\n]*)$")
  end
end)

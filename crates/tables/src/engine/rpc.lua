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

-- CE switches its children on along with it.
local function switches(m)
  return m.Options:find("moActivateChildrenAsWell", 1, true) ~= nil
end

-- What lies under it waits on its activation; one switched along has no toggle of its own (`mapping`).
local function hook(m)
  return m.Type == vtAutoAssembler or m.IsGroupHeader and switches(m)
end

local function record(m)
  local parent, script = m.Parent, (m.Script or ""):lower()
  return {
    id = m.ID, name = m.Description, parent = parent and parent.ID, kind = m.VarType, group = m.IsGroupHeader,
    hook = hook(m), switches = switches(m), hides = m.Options:find("moAlwaysHideChildren", 1, true) ~= nil,
    -- `{$lua` also finds `{$luacode`.
    lua = script:find("{$lua", 1, true) ~= nil or script:find("luacall", 1, true) ~= nil,
    hex = m.ShowAsHex, signed = m.ShowAsSigned, choices = choices(m), hotkeys = hotkeys(m),
  }
end

-- A table Impulse stripped of its Lua: its records. CE's keys for its hotkeys are off, since Impulse's fire instead;
-- `hotkey` runs one. Scripts switch synchronously, also those CE switches along with another.
local function load(request)
  local path = request.path
  -- loadFromFile on a missing file throws a Pascal exception, which skips pcall and breaks this thread. Lua's io is no
  -- way around it: it cannot open a path outside the ANSI code page.
  if not fileExists(path) then error("no table at " .. path, 0) end
  local stream = createMemoryStream()
  stream.loadFromFile(path)
  stream.Position = 0
  local loaded, why = loadTable(stream, false, true)
  stream.destroy()
  local al, records = getAddressList(), {}
  -- A failed load may leave part of the table: its keys go off too.
  for i = 0, al.Count - 1 do
    local m = al.getMemoryRecord(i)
    records[#records + 1] = record(m)
    for k = 0, m.HotkeyCount - 1 do m.Hotkey[k].Active = false end
    if m.Type == vtAutoAssembler then m.Async = false end
  end
  if loaded == false then error(why or "the table did not load", 0) end
  return { records = list(records) }
end

local function memrec(id)
  return getAddressList().getMemoryRecordByID(id) or error("no record " .. tostring(id), 0)
end

-- What a write answers: a value CE cannot reach reads "??", as a hook's value before the game ran the hooked code.
local function written(m)
  return { unreached = m.Value == "??" or nil }
end

-- As CE's list switches a record; a script's failure says why.
local function switch(m, on)
  if m.Active == on then return end
  local why
  m.OnActivationFailure = function(_, _, text) why = text end
  m.Active = on
  m.OnActivationFailure = nil
  if m.Active ~= on then error(why or (on and "not activated" or "not deactivated"), 0) end
end

-- Off as one toggle: what CE switched on along with it goes off too, children first, since CE leaves it on without
-- moDeactivateChildrenAsWell.
local function off(m)
  if switches(m) then
    for i = m.Count - 1, 0, -1 do off(m.Child[i]) end
  end
  switch(m, false)
end

-- On as one toggle: a hook switched along that stayed off undoes the whole.
local function on(top)
  switch(top, true)
  local function check(m)
    if not switches(m) then return end
    for i = 0, m.Count - 1 do
      local child = m.Child[i]
      if hook(child) and not child.Active then
        pcall(off, top)
        error(child.Description .. ": not activated", 0)
      end
      check(child)
    end
  end
  check(top)
end

local ops = {
  load = load,
  open = function(request)
    openProcess(request.pid)
    if getOpenedProcessID() ~= request.pid then error("the game did not open", 0) end
    return {}
  end,
  active = function(request)
    local m = memrec(request.id)
    if request.on then on(m) else off(m) end
    return {}
  end,
  -- A float as a number, not text CE reads in the user's locale; an integer or a list's value as text, since
  -- NumericalValue writes 0 to an integer (7.7).
  value = function(request)
    local m, value = memrec(request.id), request.value
    if type(value) == "string" then m.Value = value else m.NumericalValue = value end
    return written(m)
  end,
  hotkey = function(request)
    local m = memrec(request.id)
    local h = m.getHotkeyByID(request.hotkey) or error("no hotkey " .. tostring(request.hotkey), 0)
    h.doHotkey()
    return written(m)
  end,
  -- Every active record off, children before their parents; the ones left on are named.
  stop = function()
    local al, left = getAddressList(), {}
    for i = al.Count - 1, 0, -1 do
      local m = al.getMemoryRecord(i)
      if m.Active and not pcall(switch, m, false) then left[#left + 1] = m.Description end
    end
    if #left > 0 then error("still on: " .. table.concat(left, ", "), 0) end
    return {}
  end,
}

local function handle(line)
  local decoded, request = pcall(json.decode, line)
  local op = decoded and type(request) == "table" and ops[request.op]
  if not op then return { err = "bad request" } end
  -- An error escaping synchronize leaves this thread waiting forever.
  local synced, done, result = pcall(synchronize, function() return pcall(op, request) end)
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

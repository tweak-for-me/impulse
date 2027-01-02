-- Impulse drives this hidden CE: it dials Impulse's 127.0.0.1 port, says the token, then answers one JSON line per
-- request line. Impulse owns the listener; CE opens no port.
local port, token = tonumber(os.getenv("IMPULSE_CE_PORT")), os.getenv("IMPULSE_CE_TOKEN")
if not (port and token) then return end

-- A dialog CE shows stops it, since no one sees it: a compatibility aid for trusted scripts, not a guarantee.
showMessage = function() end
messageDialog = function() return mrCancel end
inputQuery = function() return nil end
showSelectionList = function() return -1, "" end

-- CE's UE extension calls the process-opened handler it found, none in our copy: its error opened CE's Lua window at
-- every attach, on the user's screen under Wine. Before or after the extension loads, the chain now holds.
local chained = MainForm.OnProcessOpened
MainForm.OnProcessOpened = function(...) if chained then pcall(chained, ...) end end

-- Under Wine a desktop of its own hides no window (IMPULSE_CE_HIDE): CE hides its own once up, and at each request.
local hide = os.getenv("IMPULSE_CE_HIDE") and hideAllCEWindows
if hide then createTimer(1, hide) end

-- Our own JSON: CE before 7.7 has no json module, and 7.7's writes a number past 2^32 as hex text.
local escapes = { ['"'] = '\\"', ["\\"] = "\\\\", ["\b"] = "\\b", ["\f"] = "\\f", ["\n"] = "\\n", ["\r"] = "\\r", ["\t"] = "\\t" }
local unescapes = { ['"'] = '"', ["\\"] = "\\", ["/"] = "/", b = "\b", f = "\f", n = "\n", r = "\r", t = "\t" }

-- A table with a first item is a list, any other an object.
local function encode(value)
  local kind = type(value)
  if kind == "table" then
    local out = {}
    if value[1] ~= nil then
      for _, item in ipairs(value) do out[#out + 1] = encode(item) end
      return "[" .. table.concat(out, ",") .. "]"
    end
    for key, item in pairs(value) do out[#out + 1] = encode(tostring(key)) .. ":" .. encode(item) end
    return "{" .. table.concat(out, ",") .. "}"
  elseif kind == "string" then
    -- Not %c, which takes a UTF-8 byte for a control in some locales.
    return '"' .. value:gsub('[\0-\31"\\]', function(c) return escapes[c] or ("\\u%04x"):format(c:byte()) end) .. '"'
  elseif kind == "number" then
    -- A dot whatever the locale a trusted table may set.
    return math.type(value) == "integer" and tostring(value) or (("%.17g"):format(value):gsub(",", "."))
  end
  return tostring(value == true)
end

local function decode(text)
  local at = 1
  local function fail() error("bad JSON", 0) end
  local function peek()
    at = text:find("%S", at) or fail()
    return text:sub(at, at)
  end
  -- From its opening quote to past its closing one.
  local function str()
    local out = {}
    at = at + 1
    while true do
      local stop = text:find('["\\]', at) or fail()
      out[#out + 1] = text:sub(at, stop - 1)
      local escape = text:sub(stop + 1, stop + 1)
      if text:sub(stop, stop) == '"' then
        at = stop + 1
        return table.concat(out)
      elseif escape == "u" then
        out[#out + 1] = utf8.char(tonumber(text:sub(stop + 2, stop + 5), 16) or fail())
        at = stop + 6
      else
        out[#out + 1] = unescapes[escape] or fail()
        at = stop + 2
      end
    end
  end
  local function value()
    local c = peek()
    if c == '"' then return str() end
    if c == "{" or c == "[" then
      local out, close = {}, c == "{" and "}" or "]"
      at = at + 1
      if peek() == close then
        at = at + 1
        return out
      end
      while true do
        local key
        if close == "}" then
          key = peek() == '"' and str() or fail()
          if peek() ~= ":" then fail() end
          at = at + 1
        end
        local item = value()
        if key then out[key] = item else out[#out + 1] = item end
        local after = peek()
        at = at + 1
        if after == close then return out end
        if after ~= "," then fail() end
      end
    end
    local word = text:match("^[%w.+-]+", at) or fail()
    at = at + #word
    if word == "true" or word == "false" then return word == "true" end
    if word ~= "null" then return tonumber(word) or fail() end
  end
  return value()
end

-- An empty table is written as an object: an empty list is left out.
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

-- A string's characters, a byte array's bytes, a binary's bits.
local function size(m)
  local kind = m.VarType
  if kind == "vtString" then return m.String.Size end
  if kind == "vtByteArray" then return m.Aob.Size end
  if kind == "vtBinary" then return m.Binary.Size end
end

-- A custom type CE knows: what its values are.
local function custom(m)
  local made = m.VarType == "vtCustom" and m.CustomType
  if not made then return nil end
  return made.scriptUsesString and "text" or made.scriptUsesFloat and "float" or "integer"
end

local function record(m)
  local parent, script = m.Parent, (m.Script or ""):lower()
  return {
    id = m.ID, name = m.Description, parent = parent and parent.ID, kind = m.VarType, group = m.IsGroupHeader,
    hook = hook(m), switches = switches(m), hides = m.Options:find("moAlwaysHideChildren", 1, true) ~= nil,
    -- `{$lua` also finds `{$luacode`.
    lua = script:find("{$lua", 1, true) ~= nil or script:find("luacall", 1, true) ~= nil,
    -- A timer that switches the script off again: a press, not a state.
    once = script:find("createtimer", 1, true) ~= nil
      and (script:find("memrec.setactive", 1, true) or script:find("memrec%.active%s*=%s*false")) ~= nil,
    hex = m.ShowAsHex, signed = m.ShowAsSigned, choices = choices(m), hotkeys = hotkeys(m),
    size = size(m), unicode = m.VarType == "vtString" and m.String.Unicode or nil, custom = custom(m),
    recursive = m.Count > 0 and m.Options:find("moRecursiveSetValue", 1, true) ~= nil or nil,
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

-- The game `open` checked: a trusted start script may open another process.
local opened

local function check_target()
  if opened and getOpenedProcessID() ~= opened then error("Cheat Engine opened another process", 0) end
end

local function memrec(id)
  check_target()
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
    opened = request.pid
    return {}
  end,
  active = function(request)
    local m = memrec(request.id)
    if request.on then on(m) else off(m) end
    return {}
  end,
  press = function(request)
    local m = memrec(request.id)
    off(m)
    on(m)
    return {}
  end,
  -- A float as a number, not text CE reads in the user's locale; an integer or a list's value as text, since
  -- NumericalValue writes 0 to an integer (7.7).
  value = function(request)
    local m, value = memrec(request.id), request.value
    if type(value) == "string" then m.Value = value else m.NumericalValue = value end
    return written(m)
  end,
  -- The game's values by id, one CE cannot read left out: a float through NumericalValue, an integer from its text,
  -- which CE shows in hex for a hex record.
  values = function(request)
    local wanted, out = {}, {}
    check_target()
    for _, id in ipairs(request.ids or {}) do wanted[id] = true end
    -- One walk: getMemoryRecordByID scans the list from its start each time.
    local al = getAddressList()
    for i = 0, al.Count - 1 do
      local m = al.getMemoryRecord(i)
      local text = wanted[m.ID] and m.Value
      if text and text ~= "??" then
        local float = m.VarType == "vtSingle" or m.VarType == "vtDouble" or custom(m) == "float"
        local n = float and m.NumericalValue or tonumber(text, m.ShowAsHex and 16 or 10)
        -- CE prints a hex record's bits unsigned, signed or not; Lua reads past 2^63 as negative.
        local bits = m.ShowAsHex and m.ShowAsSigned and ({ vtByte = 8, vtWord = 16, vtDword = 32 })[m.VarType]
        if n and bits and n >= 1 << (bits - 1) then n = n - (1 << bits) end
        if n and n < 0 and m.VarType == "vtQword" and not m.ShowAsSigned then n = n + 2.0 ^ 64 end
        -- JSON has no NaN or infinity.
        if n and n == n and n ~= math.huge and n ~= -math.huge then out[tostring(m.ID)] = n end
      end
    end
    return { values = out }
  end,
  hotkey = function(request)
    local m = memrec(request.id)
    local h = m.getHotkeyByID(request.hotkey) or error("no hotkey " .. tostring(request.hotkey), 0)
    h.doHotkey()
    return written(m)
  end,
  -- Every active record off, children before their parents; the ones left on are named.
  stop = function()
    -- Off in the game they were switched on in.
    if opened and getOpenedProcessID() ~= opened then openProcess(opened) end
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
  local decoded, request = pcall(decode, line)
  local op = decoded and type(request) == "table" and ops[request.op]
  if not op then return { err = "bad request" } end
  -- An error escaping synchronize leaves this thread waiting forever.
  local synced, done, result = pcall(synchronize, function()
    if hide then pcall(hide) end
    return pcall(op, request)
  end)
  if not (synced and done) then return { err = tostring(synced and result or done) } end
  return { result = result }
end

createThread(function()
  local link = connectToTCPServer("127.0.0.1", port)
  if not link then return end
  link.writeString(encode({ hello = token }) .. "\n")
  local pending = ""
  while true do
    local bytes = link.readBytesMin(1)
    if bytes == nil then break end
    pending = pending .. byteTableToString(bytes)
    for line in pending:gmatch("[^\n]*\n") do link.writeString(encode(handle(line)) .. "\n") end
    pending = pending:match("([^\n]*)$")
  end
end)

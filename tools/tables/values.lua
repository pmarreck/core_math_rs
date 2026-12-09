-- Comparing the generated tables of two versions of a Rust file by value: the
-- numbers they contain, in order, with comments, spacing and the spelling of
-- a literal ignored. A double written `1.0` equals the same double written
-- `b(0x3ff0000000000000)`; an integer written `0x00ff` equals `255`. It shows
-- that a regeneration that changed the formatting of a table (a hand-written
-- `0.0` that became `b(0x0000000000000000)`, a comment that left the table)
-- changed no value.
--
-- Usage: values.lua OLD.rs NEW.rs
--   NEW.rs has the generator's markers around each generated constant (the
--   generator's output); OLD.rs is the file as it was. Each generated
--   constant of NEW is compared with the same constant of OLD. The exit
--   status is 0 when every one agrees.

local script_dir = arg and arg[0]:match("^(.*)/[^/]*$") or "."
package.path = script_dir .. "/?.lua;" .. package.path
local bit = require("bit")
local clex = require("clex")

local function read(path)
  local file = assert(io.open(path, "rb"))
  local text = file:read("*a")
  file:close()
  return text
end

-- values(text): the list of "kind:value" strings of the numbers in `text`.
local function values(text)
  text = text:gsub("/%*.-%*/", " "):gsub("//[^\n]*", " ")
  local out, pos, negate, in_b = {}, 1, false, false
  local function push(kind, value)
    out[#out + 1] = (negate and "-" or "") .. kind .. ":" .. value
    negate = false
  end
  while pos <= #text do
    local s, e = text:find("^[%a_][%w_]*", pos)
    if s then
      -- `b(0x...)` is a double given by its bits.
      in_b = text:sub(s, e) == "b" and text:sub(e + 1, e + 1) == "("
      pos = e + 1
    elseif text:sub(pos, pos) == "-" then
      negate = true
      pos = pos + 1
    else
      s, e = text:find("^%d[%w_%.]*", pos)
      if not s then s, e = text:find("^%d", pos) end
      if s then
        local literal = text:sub(s, e):gsub("_", ""):gsub("[iu]%d+$", ""):gsub("[iu]size$", ""):gsub("f64$", "")
        -- `1.0`, `0.5e-3`: a double, compared by its bits.
        if literal:find("^%d+%.%d+") or (literal:find("e") and not literal:find("^0x")) then
          local bits = clex.double_bits(literal, false)
          if negate then bits = bit.bor(bits, bit.lshift(1ULL, 63)) end
          negate = false
          out[#out + 1] = "f64:" .. bit.tohex(bits, 16)
        elseif literal:find("^0x") then
          local digits = literal:sub(3):gsub("^0+", "")
          if in_b then
            -- A negated double: the sign is the top bit.
            local bits = clex.u64_value("0x" .. literal:sub(3))
            if negate then bits = bit.bxor(bits, bit.lshift(1ULL, 63)) end
            negate = false
            out[#out + 1] = "f64:" .. bit.tohex(bits, 16)
          else
            push("int", digits == "" and "0" or digits:lower())
          end
          in_b = false
        else
          local n = tonumber(literal)
          push("int", n == 0 and "0" or string.format("%x", n))
        end
        pos = e + 1
      else
        pos = pos + 1
      end
    end
  end
  return out
end

if not (arg and arg[0]:match("values%.lua$")) then return { values = values } end

local files = require("files")
local function lines_of(path)
  local lines = {}
  for line in (read(path) .. "\n"):gmatch("(.-)\n") do lines[#lines + 1] = line end
  return lines
end

local old_lines, new_lines = lines_of(arg[1]), lines_of(arg[2])
local compared = 0
for i, line in ipairs(new_lines) do
  local id = line:match("^%s*// BEGIN GENERATED (%S+) from ")
  if id then
    local name, occurrence = id:match("^([^#]+)#?(%d*)$")
    occurrence = tonumber(occurrence) or 1
    local new_text, j = {}, i + 1
    while not new_lines[j]:match("^%s*// END GENERATED ") do
      new_text[#new_text + 1] = new_lines[j]
      j = j + 1
    end
    local first, last = files.find_item(old_lines, name, occurrence)
    if not first then
      io.stderr:write(string.format("%s: no constant %s (number %d) to compare with\n", arg[1], name, occurrence))
      os.exit(1)
    end
    local old_text = table.concat(old_lines, "\n", first, last)
    local old, new = values(old_text:match("=(.*)$")), values(table.concat(new_text, "\n"):match("=(.*)$"))
    if #old ~= #new then
      io.stderr:write(string.format("%s: %s has %d values, its regeneration %d\n", arg[1], id, #old, #new))
      os.exit(1)
    end
    for k = 1, #old do
      if old[k] ~= new[k] then
        io.stderr:write(string.format("%s: %s: value %d is %s, its regeneration %s\n", arg[1], id, k, old[k], new[k]))
        os.exit(1)
      end
    end
    compared = compared + #old
  end
end
print(string.format("%s: %d values equal", arg[1], compared))

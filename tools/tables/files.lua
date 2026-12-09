-- The Rust files of the generated tables: reading and writing, the markers
-- that delimit the part of a file the generator owns, and rustfmt.

local M = {}

function M.read(path)
  local file = io.open(path, "rb")
  if not file then return nil end
  local text = file:read("*a")
  file:close()
  return text
end

function M.write(path, text)
  local dir = path:match("^(.*)/[^/]*$")
  if dir then os.execute(string.format("mkdir -p '%s'", dir)) end
  local file = assert(io.open(path, "wb"))
  file:write(text)
  file:close()
end

-- A region is the item between its two marker lines; everything else in a
-- file is the author's.
function M.begin_marker(name, c_file, array)
  return string.format("// BEGIN GENERATED %s from %s %s (tools/tables)", name, c_file, array)
end
function M.end_marker(name) return "// END GENERATED " .. name end

-- replace_region(text, name, begin_line, body): `text` with the lines
-- between the markers of region `name` replaced by `body`. The begin marker is
-- rewritten too, so that the C array it names is always the manifest's.
function M.replace_region(text, name, begin_line, body, path)
  local lines = {}
  for line in (text .. (text:sub(-1) == "\n" and "" or "\n")):gmatch("(.-)\n") do lines[#lines + 1] = line end
  local first, last
  for i, line in ipairs(lines) do
    local bare = line:match("^%s*(.-)%s*$")
    if bare:match("^// BEGIN GENERATED " .. name:gsub("%p", "%%%0") .. " from ") then first = i end
    if bare == M.end_marker(name) then last = i end
  end
  if not first or not last or last < first then
    error(string.format(
      "%s has no `// BEGIN GENERATED %s` ... `// END GENERATED %s` markers around the table (add them, or run with --adopt)",
      path, name, name), 0)
  end
  local out = {}
  for i = 1, first - 1 do out[#out + 1] = lines[i] end
  out[#out + 1] = begin_line
  out[#out + 1] = body
  for i = last, #lines do out[#out + 1] = lines[i] end
  return table.concat(out, "\n") .. "\n"
end

-- find_item(lines, name, occurrence): the first and last line numbers of the
-- `occurrence`-th `const name` (at any indentation), or nil.
function M.find_item(lines, name, occurrence)
  local first, seen = nil, 0
  for i, line in ipairs(lines) do
    if line:match("^%s*pub%b()%s+const " .. name .. ":") or line:match("^%s*pub const " .. name .. ":")
        or line:match("^%s*const " .. name .. ":") then
      seen = seen + 1
      if seen == occurrence then
        first = i
        break
      end
    end
  end
  if not first then return nil end
  local indent = lines[first]:match("^(%s*)")
  for i = first, #lines do
    local line = lines[i]:sub(#indent + 1)
    -- The item ends at its closing line at the item's indentation (`];`, or
    -- `]);` for a join), or on the same or the next line when it is short.
    if (lines[i]:sub(1, #indent) == indent and (line == "];" or line == "]);"))
        or (i - first <= 1 and (line:match(";%s*$") or line:match(";%s*//"))) then
      return first, i
    end
  end
  return nil
end

-- adopt_region(text, name, region, occurrence, begin_line, path): `text` with
-- markers around the `occurrence`-th `const name` (at any indentation), for a
-- file written before the generator.
function M.adopt_region(text, name, region, occurrence, begin_line, path)
  local lines = {}
  for line in text:gmatch("(.-)\n") do lines[#lines + 1] = line end
  local first, last = M.find_item(lines, name, occurrence)
  if not first then error(string.format("%s has no `const %s` number %d (or its end was not found)", path, name, occurrence), 0) end
  local out = {}
  for i = 1, first - 1 do out[#out + 1] = lines[i] end
  out[#out + 1] = begin_line
  for i = first, last do out[#out + 1] = lines[i] end
  out[#out + 1] = M.end_marker(region)
  for i = last + 1, #lines do out[#out + 1] = lines[i] end
  return table.concat(out, "\n") .. "\n"
end

-- rustfmt(text): `text` formatted as the crate's files are (cargo fmt, the
-- crate's edition).
function M.rustfmt(text)
  local maker = assert(io.popen("mktemp"))
  local tmp = maker:read("*l")
  maker:close()
  M.write(tmp, text)
  local pipe = assert(io.popen("rustfmt --edition 2024 --emit stdout < '" .. tmp .. "' 2>&1"))
  local formatted = pipe:read("*a")
  local ok = pipe:close()
  os.remove(tmp)
  if not ok then error("rustfmt failed:\n" .. formatted:sub(1, 2000), 0) end
  return formatted
end

return M

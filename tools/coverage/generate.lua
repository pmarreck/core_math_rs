-- Generates the coverage table of README.md: every function of every format
-- of the pinned CORE-MATH C, and what the crate's public exports offer for it.
--
-- Usage: luajit tools/coverage/generate.lua --c CORE_MATH_CHECKOUT [--crate DIR]
--          (--write | --check | --print)
--   --write  rewrite the generated block of the README (the documented way
--            to update it)
--   --check  fail, naming the rows that differ, unless the README's block is
--            byte for byte what is generated
--   --print  write the block to standard output
--
-- Where the data comes from:
--   * The functions of a format are the directories of src/<format> of the C
--     source (other than `support`), found by listing them, never from a list
--     kept here. A directory with no C file holds only worst cases, which is
--     all upstream has of that function ("pending upstream").
--   * The exports are the `pub` items at the top level of src/lib.rs. The
--     parser understands `pub use path::{a, b};`, `pub use path::a;` and
--     `pub fn`, and the type and constant items listed in NON_FUNCTIONS. It
--     fails on anything else (a glob, a rename, an unlisted `pub struct`, a
--     function that belongs to no format) rather than skip it, so no public
--     function can go unlisted. A parser was chosen over rustdoc JSON, which
--     needs the toolchain and a build inside the check, because lib.rs is the
--     one place that decides the exports and its few forms are all handled.
--   * A function's variants are told by name: NAME, NAME_with, NAME_status
--     and try_NAME. The first two kinds of variant must also be defined with
--     the generic `<R: Rounding>` signature that gives them all four rounding
--     modes, and every variant needs its plain function.

local FORMATS = {
  -- directory, display name, and `exports` for a format whose functions
  -- src/lib.rs exports under the C names, with the `suffix` of the C's names
  -- for the format (binary32's C functions are cr_expf for the directory exp:
  -- the export `expf` is the directory exp's, in the format that has the `f`).
  -- When another format is ported, decide its naming here; any export that no
  -- format claims keeps failing until then. The order is the order of the
  -- port (PLAN.md), so the README shows the formats with ported functions first.
  { dir = "binary64", title = "binary64 (double precision)", exports = true, suffix = "" },
  { dir = "binary32", title = "binary32 (single precision)", exports = true, suffix = "f" },
  { dir = "binary16", title = "binary16 (half precision)", exports = true, suffix = "f16" },
  { dir = "binaryb16", title = "bfloat16 (binaryb16 upstream)" },
  { dir = "binary128", title = "binary128 (quadruple precision)" },
  { dir = "binary80", title = "binary80 (x87 extended precision)" },
}

-- Public items of src/lib.rs that are not functions of a format.
local NON_FUNCTIONS = {
  HARDWARE_FMA = true, Rounding = true, RoundingMode = true, Nearest = true,
  Downward = true, Upward = true, TowardZero = true, RoundingUnproven = true,
  Status = true,
}

local BEGIN = "<!-- BEGIN GENERATED coverage"
local END = "<!-- END GENERATED coverage -->"
local BEGIN_LINE = BEGIN .. " (tools/coverage/generate.lua; regenerate with: "
  .. "nix develop -c luajit tools/coverage/generate.lua --c CORE_MATH_CHECKOUT --write) -->"

local function fail(...)
  io.stderr:write("coverage generator: ", string.format(...), "\n")
  os.exit(1)
end

local function read(path)
  local f = io.open(path, "rb")
  if not f then fail("cannot read %s", path) end
  local s = f:read("*a")
  f:close()
  return s
end

local function shell_quote(s) return "'" .. s:gsub("'", "'\\''") .. "'" end

local function lines_of(command)
  local p = io.popen(command)
  local out = {}
  for line in p:lines() do out[#out + 1] = line end
  if not p:close() then fail("command failed: %s", command) end
  table.sort(out)
  return out
end

-- The function directories of a format, with whether each has any C file.
local function functions_of(c_source, format)
  local base = c_source .. "/src/" .. format.dir
  local result = {}
  for _, name in ipairs(lines_of("find -L " .. shell_quote(base)
      .. " -mindepth 1 -maxdepth 1 -type d -printf '%f\\n'")) do
    if name ~= "support" then
      local c = lines_of("find -L " .. shell_quote(base .. "/" .. name)
        .. " -maxdepth 1 -name '*.c' -printf '%f\\n'")
      result[#result + 1] = { name = name, has_c = #c > 0 }
    end
  end
  if #result == 0 then fail("no functions found under %s", base) end
  return result
end

-- The names of the public functions of lib.rs.
local function exports_of(crate)
  local text = read(crate .. "/src/lib.rs")
  local names, seen = {}, {}
  local function add(name, statement)
    if not name:match("^[A-Za-z_][A-Za-z0-9_]*$") then
      fail("src/lib.rs: cannot read the export %q in %q", name, statement)
    end
    if NON_FUNCTIONS[name] then return end
    if not name:match("^[a-z][a-z0-9_]*$") then
      fail("src/lib.rs: the public item %s is neither a function nor listed in NON_FUNCTIONS", name)
    end
    if not seen[name] then seen[name] = true; names[#names + 1] = name end
  end
  local pending
  for line in (text .. "\n"):gmatch("(.-)\n") do
    line = line:gsub("//.*$", "")
    if pending then
      pending = pending .. " " .. line
    elseif line:match("^pub[ %(]") and not line:match("^pub%(") then
      pending = line
    end
    if pending then
      local statement = pending
      local kind = statement:match("^pub%s+(%a+)")
      if kind == "use" then
        if statement:find(";", 1, true) then
          pending = nil
          local body = statement:match("^pub%s+use%s+(.-)%s*;")
          if body:find("*", 1, true) or body:find(" as ", 1, true) then
            fail("src/lib.rs: a glob or rename in %q is not understood", statement)
          end
          local list = body:match("{(.*)}$")
          if list then
            for item in list:gmatch("[^,]+") do
              add(item:match("^%s*(.-)%s*$"), statement)
            end
          else
            add(body:match("([^:]+)$"), statement)
          end
        end
      elseif kind == "fn" then
        pending = nil
        add(statement:match("^pub%s+fn%s+([%w_]+)"), statement)
      elseif kind == "struct" or kind == "const" or kind == "enum" or kind == "trait" then
        pending = nil
        add(statement:match("^pub%s+%a+%s+([%w_]+)"), statement)
      else
        fail("src/lib.rs: the public item %q is not understood", statement)
      end
    end
  end
  if pending then fail("src/lib.rs: an unterminated public item %q", pending) end
  return names
end

-- Whether some file of src defines `pub fn NAME<R: Rounding>(`.
local function defines_generic(crate, name)
  local pattern = "pub fn " .. name .. "<R: Rounding>("
  local p = io.popen("find " .. shell_quote(crate .. "/src") .. " -name '*.rs'")
  for path in p:lines() do
    if read(path):find(pattern, 1, true) then p:close(); return true end
  end
  p:close()
  return false
end

-- Capabilities per exporting format and function directory name: caps[dir][name].
-- An export `NAME`, `NAME_with`, `NAME_status` or `try_NAME` belongs to the first
-- exporting format whose function `FUNCTION` has the name NAME is FUNCTION followed by
-- the format's suffix.
local function capabilities(crate, names, formats)
  local known = {}
  for _, format in ipairs(formats) do
    known[format.dir] = {}
    for _, f in ipairs(format.functions) do known[format.dir][f.name .. format.suffix] = f.name end
  end
  local set = {}
  for _, n in ipairs(names) do set[n] = true end
  local caps = {}
  for _, format in ipairs(formats) do caps[format.dir] = {} end
  local function cap(format, base)
    caps[format.dir][base] = caps[format.dir][base] or { plain = false, with = false, status = false, try = false }
    return caps[format.dir][base]
  end
  for _, n in ipairs(names) do
    local base, kind = n, "plain"
    local try = n:match("^try_(.+)$")
    local with = n:match("^(.+)_with$")
    local status = n:match("^(.+)_status$")
    if try then base, kind = try, "try"
    elseif with then base, kind = with, "with"
    elseif status then base, kind = status, "status" end
    -- The reentrant API also returns cr_lgamma's signgam. Require a
    -- matching value-only export so it cannot inflate the coverage table.
    if base == "lgamma_r" then
      local value = n:gsub("^lgamma_r", "lgamma")
      if not set[value] then fail("the export %s requires %s", n, value) end
      base = "lgamma"
    end
    local owner
    for _, format in ipairs(formats) do
      if known[format.dir][base] then owner = format; break end
    end
    if not owner then
      fail("the export %s has no function %s in the pinned C of the exporting formats "
        .. "(add the format's naming to FORMATS if it belongs to another format)", n, base)
    end
    if kind ~= "plain" and not set[base] then
      fail("the export %s has no plain %s", n, base)
    end
    if (kind == "with" or kind == "status") and not defines_generic(crate, n) then
      fail("the export %s is not defined as `pub fn %s<R: Rounding>(`", n, n)
    end
    cap(owner, known[owner.dir][base])[kind] = true
  end
  return caps
end

local function generate(c_source, crate)
  local out = { BEGIN_LINE, "" }
  local exporting = {}
  for _, format in ipairs(FORMATS) do
    if format.exports then
      exporting[#exporting + 1] = { dir = format.dir, suffix = format.suffix, functions = functions_of(c_source, format) }
    end
  end
  local names = exports_of(crate)
  local caps = capabilities(crate, names, exporting)
  local total, ported_total = 0, 0
  local summary, sections = {}, {}
  for _, format in ipairs(FORMATS) do
    local functions = functions_of(c_source, format)
    local fcaps = caps[format.dir] or {}
    local ported = 0
    local rows = {}
    for _, f in ipairs(functions) do
      local c = fcaps[f.name]
      -- A format with a suffix lists the C's names (cr_expf: `expf`), which are also the
      -- crate's exports; the other formats list the directory's name. So no row of one format
      -- is the line of another's (the check compares lines).
      local shown = f.name .. (format.suffix or "")
      local mark = function(on) return on and "yes" or "-" end
      if c then
        ported = ported + 1
        rows[#rows + 1] = string.format("| `%s` | ported | %s | %s | %s | %s |", shown,
          mark(c.plain), mark(c.with), mark(c.status), mark(c.try))
      elseif f.has_c then
        rows[#rows + 1] = string.format("| `%s` | not yet ported |  |  |  |  |", shown)
      else
        rows[#rows + 1] = string.format("| `%s` | pending upstream (worst cases only) |  |  |  |  |", shown)
      end
    end
    total = total + #functions
    ported_total = ported_total + ported
    summary[#summary + 1] = string.format("| %s | %d of %d |", format.title, ported, #functions)
    -- Each format's table folds (GitHub renders <details>); a format with a
    -- ported function starts open. The blank lines let the table render inside.
    sections[#sections + 1] = ported > 0 and "<details open>" or "<details>"
    sections[#sections + 1] = string.format("<summary>%s: %d of %d functions ported</summary>", format.title, ported, #functions)
    sections[#sections + 1] = ""
    sections[#sections + 1] = "| Function | State | Nearest | All four modes (`_with`) | Status (`_status`) | `try_` form |"
    sections[#sections + 1] = "| --- | --- | --- | --- | --- | --- |"
    for _, row in ipairs(rows) do sections[#sections + 1] = row end
    sections[#sections + 1] = ""
    sections[#sections + 1] = "</details>"
    sections[#sections + 1] = ""
  end
  out[#out + 1] = "| Format | Ported |"
  out[#out + 1] = "| --- | --- |"
  for _, line in ipairs(summary) do out[#out + 1] = line end
  out[#out + 1] = string.format("| all formats | %d of %d |", ported_total, total)
  out[#out + 1] = ""
  for _, line in ipairs(sections) do out[#out + 1] = line end
  out[#out + 1] = END
  return table.concat(out, "\n")
end

-- Splits README text around its generated block.
local function split(readme, path)
  local b = readme:find(BEGIN, 1, true)
  local e1, e2 = readme:find(END, 1, true)
  if not b or not e1 then fail("%s has no generated coverage block (%s ... %s)", path, BEGIN, END) end
  return readme:sub(1, b - 1), readme:sub(b, e2), readme:sub(e2 + 1)
end

local function line_set(text)
  local set = {}
  for line in (text .. "\n"):gmatch("(.-)\n") do set[line] = true end
  return set
end

local args = { c = nil, crate = ".", mode = nil }
do
  local i = 1
  while i <= #arg do
    local a = arg[i]
    if a == "--c" then args.c = arg[i + 1]; i = i + 2
    elseif a == "--crate" then args.crate = arg[i + 1]; i = i + 2
    elseif a == "--write" or a == "--check" or a == "--print" then args.mode = a; i = i + 1
    else fail("unknown argument %s", a) end
  end
end
if not args.c or not args.mode then fail("usage: --c CORE_MATH_CHECKOUT [--crate DIR] (--write | --check | --print)") end

local expected = generate(args.c, args.crate)
if args.mode == "--print" then
  print(expected)
  return
end
local path = args.crate .. "/README.md"
local readme = read(path)
local head, current, tail = split(readme, path)
if args.mode == "--write" then
  local f = assert(io.open(path, "wb"))
  f:write(head, expected, tail)
  f:close()
elseif current ~= expected then
  local want, have = line_set(expected), line_set(current)
  local reported = false
  for line in (current .. "\n"):gmatch("(.-)\n") do
    if not want[line] then
      io.stderr:write("README coverage table has a row or line no function or export backs: ", line, "\n")
      reported = true
    end
  end
  for line in (expected .. "\n"):gmatch("(.-)\n") do
    if not have[line] then
      io.stderr:write("README coverage table lacks the row or line: ", line, "\n")
      reported = true
    end
  end
  if not reported then io.stderr:write("README coverage table rows are out of order\n") end
  fail("README.md is not the table generated from the pinned C and the crate's exports; "
    .. "regenerate it with: nix develop -c luajit tools/coverage/generate.lua --c CORE_MATH_CHECKOUT --write")
end

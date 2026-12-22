-- The table generator of core_math_rs.
--
-- Every table of the Rust port that comes from an array of CORE-MATH's C is
-- written by this program from the pinned C source, so that no value is
-- typed or converted by hand. The manifest (tools/tables/manifest/*.lua)
-- maps each Rust table to its C array; ./test regenerates every table from
-- the pinned C and requires the committed files to match.
--
-- Regenerate the committed tables (inside the project's development shell,
-- which has luajit and rustfmt; CORE_MATH_SRC is a checkout of CORE-MATH at
-- the revision pinned in flake.nix, the directory that holds src/binary64):
--
--   nix develop -c luajit tools/tables/generate.lua --c "$CORE_MATH_SRC" --write
--
-- Usage: generate.lua --c CORE_MATH_SRC [--crate DIR] (--write | --out DIR)
--                     [--adopt] [--new] [--literals] [--manifest DIR]
--
--   --c DIR       the CORE-MATH checkout (the directory holding src/binary64;
--                 a manifest entry with C file `binary32/exp/expf.c` reads
--                 src/binary32/exp/expf.c of it)
--   --crate DIR   the crate (default: the current directory)
--   --write       rewrite the generated regions of the crate's files in place
--   --out DIR     write the regenerated files under DIR instead (the check
--                 then compares them with the crate's)
--   --adopt       first put the region markers around the existing constants
--                 (for a table written before it was in the manifest)
--   --manifest DIR  read the manifest from DIR (default: manifest beside this file)
--   --new         create a file that does not exist yet, from a template
--                 (the C file's license header, the provenance line, the
--                 imports of the table's kind) instead of failing
--   --literals    print every floating literal of the generated tables with
--                 the bits it was converted to, for the check that compares
--                 them with the C compiler's own conversion
--
-- Layout: the generator owns the lines between
-- `// BEGIN GENERATED NAME from FILE ARRAY` and `// END GENERATED NAME`, one
-- region per table constant. The copyright header, the provenance line, the
-- `//!` and `///` documentation and the `use` lines stay as written. The
-- region holds exactly the `const` item, so a regeneration changes nothing
-- else and a diff shows only a changed table. The text is formatted by
-- rustfmt, as `cargo fmt --check` requires.

local script_dir = arg[0]:match("^(.*)/[^/]*$") or "."
package.path = script_dir .. "/?.lua;" .. package.path

local bit = require("bit")
local clex = require("clex")
local render = require("render")
local files = require("files")
local scan = require("scan")

local function fail(message)
  io.stderr:write("table generator: ", message, "\n")
  os.exit(1)
end

-- Options -----------------------------------------------------------------------

local options = { crate = ".", adopt = false, new = false, literals = false, write = false }
do
  local i = 1
  while i <= #arg do
    local a = arg[i]
    if a == "--c" then options.c, i = arg[i + 1], i + 2
    elseif a == "--crate" then options.crate, i = arg[i + 1], i + 2
    elseif a == "--manifest" then options.manifest, i = arg[i + 1], i + 2
    elseif a == "--out" then options.out, i = arg[i + 1], i + 2
    elseif a == "--write" then options.write, i = true, i + 1
    elseif a == "--adopt" then options.adopt, i = true, i + 1
    elseif a == "--new" then options.new, i = true, i + 1
    elseif a == "--literals" then options.literals, i = true, i + 1
    else fail("unknown argument " .. tostring(a)) end
  end
end
if not options.c then fail("--c CORE_MATH_SRC is required") end
if not options.write and not options.out and not options.literals then fail("one of --write, --out DIR or --literals is required") end
if options.write and options.out then fail("--write and --out are exclusive") end
local c_root = options.c .. "/src/"

-- source_path(c_file): the path of a manifest's C file under src of the
-- checkout. A manifest names a binary64 file without its format (`exp/exp.c`)
-- and a file of another format with it (`binary32/exp/expf.c`).
local function source_path(c_file)
  if c_file:match("^binary%d+/") then return c_file end
  return "binary64/" .. c_file
end

-- Manifest ------------------------------------------------------------------------

local function load_manifest()
  local pipe = assert(io.popen("ls '" .. (options.manifest or (script_dir .. "/manifest")) .. "'/*.lua | LC_ALL=C sort"))
  local tables, exempt = {}, {}
  for path in pipe:lines() do
    local chunk = assert(loadfile(path))
    local part = chunk()
    for _, entry in ipairs(part.tables or {}) do
      entry.c = entry.c or part.c
      entry.manifest = path:match("[^/]*$")
      tables[#tables + 1] = entry
    end
    for _, entry in ipairs(part.exempt or {}) do exempt[#exempt + 1] = entry end
  end
  pipe:close()
  return tables, exempt
end

-- Generation ------------------------------------------------------------------------

local c_cache = {}
local function c_tokens(c_file)
  if not c_cache[c_file] then
    local text = files.read(c_root .. source_path(c_file))
    if not text then fail("the C file " .. c_file .. " is not in the CORE-MATH checkout") end
    c_cache[c_file] = { tokens = clex.tokenize(text), text = text }
  end
  return c_cache[c_file].tokens
end

-- part_path(rust, k): `src/erf/tables_c.rs`, 2 -> `src/erf/tables_c_2.rs`.
local function part_path(rust, k) return (rust:gsub("%.rs$", "_" .. k .. ".rs")) end

-- regions: {file = {{name =, begin_line =, body =, c =, array =}, ...}}
local regions, region_order, claimed = {}, {}, {}
local literals = {}

-- The constants of a file that the manifest generates, by name and how many
-- of that name (a name can repeat in different functions of one file).
local generated_count = {}

local function add_region(file, region)
  local key = file .. "\0" .. region.id
  if claimed[key] then fail(string.format("the table %s of %s is in the manifest twice", region.id, file)) end
  claimed[key] = true
  local count_key = file .. "\0" .. region.name
  generated_count[count_key] = (generated_count[count_key] or 0) + 1
  if not regions[file] then
    regions[file] = {}
    region_order[#region_order + 1] = file
  end
  table.insert(regions[file], region)
end

local function collect_literals(node, kind_name)
  if node.kind == "list" then
    for _, item in ipairs(node.items) do collect_literals(item, kind_name) end
  elseif kind_name == "f64" and node.kind == "num" then
    local text = (node.negative and "-" or "") .. node.text
    literals[#literals + 1] = text .. " " .. bit.tohex(clex.double_bits(node.text, node.negative), 16)
  end
end

local function plan_table(entry)
  local what = string.format("%s (%s): table %s", entry.manifest, entry.c or "?", entry.name or "?")
  for _, key in ipairs { "rust", "name", "c", "array", "kind" } do
    if not entry[key] then fail(what .. ": the manifest entry has no `" .. key .. "`") end
  end
  local kind = render.get_kind(entry.kind)
  if not kind then fail(what .. ": unknown kind " .. entry.kind) end
  local ok, err = pcall(function()
    local node, dims = clex.find_array(c_tokens(entry.c), entry.array, entry.nth or 1, what)
    if kind.requires and not c_cache[entry.c].text:gsub("%s+", " "):find(kind.requires, 1, true) then
      error(what .. ": the C does not contain `" .. kind.requires .. "`, which the kind " .. entry.kind .. " relies on", 0)
    end
    render.pad(node, dims, kind, what)
    local sizes = render.shape(node, what, kind)
    -- A kind of aggregate elements (a struct) reads them as leaves, so the
    -- shape stops there; a scalar kind's elements are numbers.
    local rows = node.items
    collect_literals(node, entry.kind)
    local visibility = entry.vis or "pub(super)"
    -- The region of the n-th constant of that name in a file is `NAME#n`.
    local occurrence = entry.occurrence or 1
    local id = occurrence > 1 and (entry.name .. "#" .. occurrence) or entry.name
    local begin_line = files.begin_marker(id, entry.c, entry.array)
    if not entry.split then
      add_region(entry.rust, {
        name = entry.name, id = id, occurrence = occurrence, begin_line = begin_line, entry = entry, kind = kind,
        body = render.const_item(visibility, entry.name, kind, rows, sizes, node.tail),
      })
      return
    end
    local part_names, part_uses, k = {}, {}, 0
    for first = 1, #rows, entry.split do
      k = k + 1
      local last = math.min(first + entry.split - 1, #rows)
      local slice = {}
      for i = first, last do slice[#slice + 1] = rows[i] end
      local part_sizes = {}
      for depth, size in ipairs(sizes) do part_sizes[depth] = size end
      part_sizes[1] = #slice
      local part_name = entry.name .. "_" .. k
      part_names[k] = part_name
      local module = part_path(entry.rust, k):match("([^/]*)%.rs$")
      part_uses[k] = string.format("use super::%s::%s;", module, part_name)
      add_region(part_path(entry.rust, k), {
        name = part_name, id = part_name, occurrence = 1, begin_line = files.begin_marker(part_name, entry.c, entry.array), entry = entry, kind = kind,
        body = render.const_item(visibility, part_name, kind, slice, part_sizes, last == #rows and node.tail or nil),
      })
    end
    add_region(entry.rust, {
      name = entry.name, id = id, occurrence = occurrence, begin_line = begin_line, entry = entry, kind = kind,
      uses = part_uses,
      body = render.join_item(visibility, entry.name, kind, sizes, part_names),
    })
  end)
  if not ok then fail(tostring(err):gsub("^table generator: ", "")) end
end

-- A new file: the license header of the C file, the provenance line, the
-- documentation and imports of the first table.
local function template(file, regs)
  local entry = regs[1].entry
  local text = c_cache[entry.c].text
  local header = text:match("^%s*/%*(.-)%*/")
  if not header then fail(file .. ": " .. entry.c .. " has no leading comment to take the license header from") end
  local lines = {}
  for line in (header .. "\n"):gmatch("(.-)\n") do
    line = line:gsub("^%s*%*? ?", ""):gsub("%s+$", "")
    lines[#lines + 1] = line == "" and "//" or ("// " .. line)
  end
  while lines[#lines] == "//" do lines[#lines] = nil end
  while lines[1] == "//" do table.remove(lines, 1) end
  local out = { table.concat(lines, "\n"), "//",
    string.format("// ExNative translated these tables into Rust from src/%s of CORE-MATH at the revision pinned in flake.nix.", source_path(entry.c)),
    "", "//! " .. (entry.doc or ("The tables of the port of " .. entry.c .. ".")), "" }
  local seen = {}
  for _, region in ipairs(regs) do
    for _, use in ipairs(region.kind.uses) do
      if not seen[use] then
        seen[use] = true
        out[#out + 1] = use
      end
    end
  end
  for _, region in ipairs(regs) do
    for _, use in ipairs(region.uses or {}) do out[#out + 1] = use end
  end
  if regs[1].body:find("join%(") then out[#out + 1] = "use crate::join;" end
  out[#out + 1] = ""
  for _, region in ipairs(regs) do
    out[#out + 1] = "/// " .. (region.entry.doc or ("The table `" .. region.entry.array .. "` of " .. region.entry.c .. "."))
    out[#out + 1] = files.begin_marker(region.id, region.entry.c, region.entry.array)
    out[#out + 1] = region.body
    out[#out + 1] = files.end_marker(region.id)
    out[#out + 1] = ""
  end
  return table.concat(out, "\n")
end

local function code_lines(text)
  local count = 0
  for line in text:gmatch("[^\n]+") do
    if not line:match("^%s*//") and line:match("%S") then count = count + 1 end
  end
  return count
end

-- The files this run created from a template; they are not in the crate yet.
local created = {}

local function generate_file(file, regs)
  local path = options.crate .. "/" .. file
  local text = files.read(path)
  if not text then
    if not options.new then fail(file .. " does not exist (use --new to create it from a template)") end
    text = template(file, regs)
    created[file] = true
  elseif options.adopt then
    for _, region in ipairs(regs) do
      if not text:find("// BEGIN GENERATED " .. region.id:gsub("%p", "%%%0") .. " from ") then
        local ok, adopted = pcall(files.adopt_region, text, region.name, region.id, region.occurrence, region.begin_line, file)
        if not ok then fail(tostring(adopted)) end
        text = adopted
      end
    end
  end
  for _, region in ipairs(regs) do
    local ok, replaced = pcall(files.replace_region, text, region.id, region.begin_line, region.body, file)
    if not ok then fail(tostring(replaced)) end
    text = replaced
  end
  text = files.rustfmt(text)
  local lines = code_lines(text)
  if lines >= 500 then
    fail(string.format("%s would have %d code lines (the limit is 500): give the table a smaller `split`", file, lines))
  end
  return text
end

local function check_coverage(exempt)
  local exempted = {}
  for _, entry in ipairs(exempt) do
    if not entry.reason or entry.reason == "" then fail("the exemption of " .. entry.file .. " gives no reason") end
    for _, name in ipairs(entry.names) do
      local key = entry.file .. "\0" .. name
      exempted[key] = (exempted[key] or 0) + 1
    end
  end
  local found = scan.find(options.crate, scan.rust_files(options.crate))
  local problems, seen = {}, {}
  for file, names in pairs(found) do
    for _, name in ipairs(names) do
      local key = file .. "\0" .. name
      seen[key] = (seen[key] or 0) + 1
    end
  end
  local keys = {}
  for key in pairs(seen) do keys[key] = true end
  for key in pairs(exempted) do keys[key] = true end
  for key in pairs(generated_count) do keys[key] = true end
  for key in pairs(keys) do
    local file, name = key:match("^(.-)%z(.*)$")
    local have, covered = seen[key] or 0, (generated_count[key] or 0) + (exempted[key] or 0)
    if have > covered then
      problems[#problems + 1] = string.format(
        "%s: table constant %s is neither generated nor exempt in tools/tables/manifest (%d in the file, %d in the manifest)", file, name, have, covered)
    elseif have < covered and not created[file] then
      problems[#problems + 1] = string.format(
        "%s: the manifest lists %d of %s (generated or exempt) but the file has %d", file, covered, name, have)
    end
  end
  table.sort(problems)
  if #problems > 0 then fail(table.concat(problems, "\ntable generator: ")) end
end

-- Main ------------------------------------------------------------------------------

local tables, exempt = load_manifest()
for _, entry in ipairs(tables) do plan_table(entry) end

if options.literals then
  for _, line in ipairs(literals) do print(line) end
  os.exit(0)
end

local out_dir = options.write and options.crate or options.out
table.sort(region_order)
for _, file in ipairs(region_order) do
  files.write(out_dir .. "/" .. file, generate_file(file, regions[file]))
end
-- After the files, so that a table too long for its file is reported as that
-- even when the same change leaves a stale part file behind.
check_coverage(exempt)

io.stderr:write(string.format("table generator: %d tables, %d files, %d exempt constants\n", #tables, #region_order, (function()
  local n = 0
  for _, entry in ipairs(exempt) do n = n + #entry.names end
  return n
end)()))

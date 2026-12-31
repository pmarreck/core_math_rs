-- Rendering the parsed C tables as Rust source.
--
-- A table is rendered as one `const` item whose elements are the C's, in the
-- C's order. How one element is written is the table's `kind`; the kinds are
-- listed below, and a table whose C element has no kind here is an error.

local bit = require("bit")
local clex = require("clex")

local M = {}

local function hex64(value) return "0x" .. bit.tohex(value, 16) end

-- A plain integer literal is kept as the C writes it (hexadecimal or
-- decimal, sign included), so that the Rust file reads like the C.
local function verbatim(node)
  assert(node.kind == "num" and not clex.is_float(node.text), "an integer literal was expected")
  local text = node.text:gsub("[uUlL]+$", "")
  return (node.negative and "-" or "") .. text
end

local function field(node, name)
  return verbatim(assert(node.fields[name], "missing field ." .. name))
end

local function struct_args(node, names)
  assert(node.kind == "struct", "a designated initializer {.name = ...} was expected")
  local seen = 0
  for _ in pairs(node.fields) do seen = seen + 1 end
  assert(seen == #names, "the struct has other fields than " .. table.concat(names, ", "))
  local args = {}
  for i, name in ipairs(names) do args[i] = field(node, name) end
  return table.concat(args, ", ")
end

-- Each kind: base, the Rust element type; leaf(node), the Rust text of one
-- element; uses, the `use` lines a new file needs.
M.kinds = {
  -- A double: its bits, as the crate's `b` constructor.
  f64 = {
    base = "f64",
    uses = { "use crate::b;" },
    zero = "0",
    leaf = function(node)
      assert(node.kind == "num", "a number was expected")
      return "b(" .. hex64(clex.double_bits(node.text, node.negative)) .. ")"
    end,
  },
  -- An unsigned 64-bit integer, 16 hexadecimal digits.
  u64 = {
    base = "u64",
    uses = {},
    zero = "0",
    leaf = function(node)
      assert(node.kind == "num" and not node.negative, "an unsigned integer was expected")
      return hex64(clex.u64_value(node.text))
    end,
  },
  -- An unsigned 128-bit integer written `U128(low, high)` in the C, which
  -- defines the macro that way (little-endian); the generator requires the
  -- definition to be there.
  u128 = {
    base = "u128",
    uses = {},
    requires = "#define U128(l,h) (((u128)h)<<64 | (u128)l)",
    leaf = function(node)
      assert(node.kind == "call" and node.name == "U128" and #node.args == 2, "U128(low, high) was expected")
      local low, high = clex.u64_value(node.args[1].text), clex.u64_value(node.args[2].text)
      return hex64(high) .. "_" .. bit.tohex(low, 16)
    end,
  },
  -- An unsigned 128-bit integer written as the union `u128_u` of the C,
  -- `{.bl = LOW, .bh = HIGH}` (the low and the high 64-bit words).
  u128_words = {
    base = "u128",
    uses = {},
    is_element = function(node) return node.kind == "struct" end,
    leaf = function(node)
      assert(node.kind == "struct" and node.fields.bl and node.fields.bh, "{.bl = ..., .bh = ...} was expected")
      local low, high = clex.u64_value(node.fields.bl.text), clex.u64_value(node.fields.bh.text)
      return hex64(high) .. "_" .. bit.tohex(low, 16)
    end,
  },
  u16 = { base = "u16", uses = {}, zero = "0", leaf = verbatim },
  -- A float of the C's union `b32u32_u` ({float f; uint32_t u;}), as the bits
  -- of the float in a u32, 8 hexadecimal digits: an element written
  -- `{0x1.8p+1}` (the float, which must be exactly one: a literal that needs
  -- more than 24 bits is an error), `{0}` or `{.u = 0x7f800000}` (the bits).
  -- Eight digits and a `0x` are ten characters, which rustfmt packs several to
  -- a line, so a table of 2048 elements is a few hundred lines.
  b32 = {
    base = "u32",
    uses = {},
    zero = "0",
    is_element = function(node)
      return node.kind == "struct" or (node.kind == "list" and #node.items == 1 and node.items[1].kind == "num")
    end,
    leaf = function(node)
      if node.kind == "struct" then
        assert(node.fields.u and node.fields.f == nil and #node.order == 1, "{.u = BITS} was expected")
        return "0x" .. bit.tohex(clex.u64_value(node.fields.u.text), 8)
      end
      assert(node.kind == "list" and #node.items == 1 and node.items[1].kind == "num", "{NUMBER} was expected")
      local number = node.items[1]
      return "0x" .. bit.tohex(clex.float_bits(number.text, number.negative), 8)
    end,
  },
  -- An unsigned 64-bit integer as the C writes it (decimal or hexadecimal).
  u64_text = { base = "u64", uses = {}, zero = "0", leaf = verbatim },
  -- The bits of a double, as a u64, 16 hexadecimal digits: the C's array of
  -- doubles read as integers.
  u64_of_f64 = {
    base = "u64",
    uses = {},
    zero = "0",
    leaf = function(node)
      assert(node.kind == "num", "a number was expected")
      return hex64(clex.double_bits(node.text, node.negative))
    end,
  },
  -- A struct of two small integers, as a tuple in the C's field order.
  pair_u16_i16 = {
    base = "(u16, i16)",
    uses = {},
    is_element = function(node) return node.kind == "list" and node.items[1].kind == "num" end,
    leaf = function(node)
      assert(node.kind == "list" and #node.items == 2, "a pair {c0, c1} was expected")
      return "(" .. verbatim(node.items[1]) .. ", " .. verbatim(node.items[2]) .. ")"
    end,
  },
  -- A struct {int; double; double; double} written positionally in the C, as
  -- a tuple in the C's field order (the integer as written, the doubles as bits).
  i32_f64x3 = {
    base = "(i32, f64, f64, f64)",
    uses = { "use crate::b;" },
    is_element = function(node) return node.kind == "list" and node.items[1].kind == "num" end,
    leaf = function(node)
      assert(node.kind == "list" and #node.items == 4, "a struct {int, double, double, double} was expected")
      local parts = { verbatim(node.items[1]) }
      for i = 2, 4 do
        local item = node.items[i]
        assert(item.kind == "num", "a number was expected")
        parts[i] = "b(" .. hex64(clex.double_bits(item.text, item.negative)) .. ")"
      end
      return "(" .. table.concat(parts, ", ") .. ")"
    end,
  },
  -- The multiple-word numbers of CORE-MATH's dint.h, qint.h and tint.h.
  dint = {
    base = "Dint",
    uses = { "use super::dint::{Dint, d};" },
    leaf = function(node) return "d(" .. struct_args(node, { "hi", "lo", "ex", "sgn" }) .. ")" end,
  },
  qint = {
    base = "Qint",
    uses = { "use super::qint::{Qint, q};" },
    leaf = function(node) return "q(" .. struct_args(node, { "hh", "hl", "lh", "ll", "ex", "sgn" }) .. ")" end,
  },
  tint = {
    base = "Tint",
    uses = { "use super::tint::Tint;" },
    leaf = function(node) return "Tint::new(" .. struct_args(node, { "h", "m", "l", "ex", "sgn" }) .. ")" end,
  },
}

-- is_element(kind, node): whether `node` is one element of the table, not a
-- row of elements; a pair is a list, but one element.
-- get_kind(name): a kind of the list above, or `int:TYPE`, the C's integers
-- as written, in a Rust integer type that may differ from the C's.
function M.get_kind(name)
  if M.kinds[name] then return M.kinds[name] end
  local base = name:match("^int:([iu]%d+)$") or name:match("^int:([iu]size)$")
  if base then return { base = base, uses = {}, zero = "0", leaf = verbatim } end
  return nil
end

local function is_element(kind, node)
  if kind.is_element then return kind.is_element(node) end
  return node.kind ~= "list"
end

-- shape(node): the sizes of the nested lists of `node`, outermost first,
-- checking that every list at one depth has the same length and that the
-- elements all sit at one depth.
local function shape(node, what, kind)
  local sizes = {}
  local level = { node }
  while not is_element(kind, level[1]) do
    local size = #level[1].items
    local nextlevel = {}
    for _, list in ipairs(level) do
      assert(list.kind == "list" and #list.items == size, what .. ": the initializer is not rectangular")
      assert(not is_element(kind, list), what .. ": the initializer is not rectangular")
      for _, item in ipairs(list.items) do nextlevel[#nextlevel + 1] = item end
    end
    sizes[#sizes + 1] = size
    assert(size > 0, what .. ": an empty list")
    level = nextlevel
  end
  for _, leaf in ipairs(level) do assert(is_element(kind, leaf), what .. ": the initializer is not rectangular") end
  return sizes
end
M.shape = shape

-- pad(node, dims, kind, what): the initializer completed the way C completes
-- it: a list shorter than its declared size is followed by zeros. Only the
-- kinds with a zero element can be padded.
local function zero_of(dims, depth, kind, what)
  if depth > #dims then
    assert(kind.zero, what .. ": the C initializer is shorter than its declared size, and this kind has no zero element")
    return { kind = "num", text = kind.zero, negative = false }
  end
  assert(dims[depth], what .. ": cannot pad an undeclared dimension")
  local items = {}
  for i = 1, dims[depth] do items[i] = zero_of(dims, depth + 1, kind, what) end
  return { kind = "list", items = items }
end

function M.pad(node, dims, kind, what, depth)
  depth = depth or 1
  if depth > #dims or is_element(kind, node) then return end
  if node.kind ~= "list" then error(what .. ": a list was expected at depth " .. depth, 0) end
  local declared = dims[depth]
  if declared then
    if #node.items > declared then
      error(string.format("%s: %d initializers for a dimension of %d", what, #node.items, declared), 0)
    end
    while #node.items < declared do node.items[#node.items + 1] = zero_of(dims, depth + 1, kind, what) end
  end
  for _, item in ipairs(node.items) do M.pad(item, dims, kind, what, depth + 1) end
end

-- type_of(base, sizes): the Rust array type, such as `[[f64; 2]; 64]`.
function M.type_of(base, sizes)
  local text = base
  for depth = #sizes, 1, -1 do text = string.format("[%s; %d]", text, sizes[depth]) end
  return text
end

local render_node

-- items_text(items, tail, kind): the items of a list one per line, each
-- followed by its comma, with the C's comments before and after them as `//`
-- comments, and the comments `tail` that follow the last item.
local function items_text(items, tail, kind)
  local lines = {}
  for _, item in ipairs(items) do
    for _, comment in ipairs(item.lead or {}) do lines[#lines + 1] = "// " .. comment end
    local text = render_node(item, kind) .. ","
    local trail = item.trail or {}
    if trail[1] then text = text .. " // " .. trail[1] end
    lines[#lines + 1] = text
    for i = 2, #trail do lines[#lines + 1] = "// " .. trail[i] end
  end
  for _, comment in ipairs(tail or {}) do lines[#lines + 1] = "// " .. comment end
  return table.concat(lines, "\n")
end

-- A list is written on one line unless the C has comments in it.
function render_node(node, kind)
  if not is_element(kind, node) then
    local commented = node.tail and #node.tail > 0
    for _, item in ipairs(node.items) do
      if item.lead or item.trail then commented = true end
    end
    if commented then return "[\n" .. items_text(node.items, node.tail, kind) .. "\n]" end
    local parts = {}
    for i, item in ipairs(node.items) do parts[i] = render_node(item, kind) end
    return "[" .. table.concat(parts, ", ") .. "]"
  end
  return kind.leaf(node)
end

-- const_item(spec, kind, rows, sizes): the Rust `const` item of one table
-- (or of one part of it). `rows` are the outermost elements of the C
-- initializer, `sizes` the shape of those rows.
function M.const_item(visibility, name, kind, rows, sizes, tail)
  local prefix = visibility ~= "" and (visibility .. " ") or ""
  return string.format("%sconst %s: %s = [\n%s\n];", prefix, name, M.type_of(kind.base, sizes), items_text(rows, tail, kind))
end

-- join_item(visibility, name, kind, sizes, part_names): the item that joins
-- the parts of a table split over several files.
function M.join_item(visibility, name, kind, sizes, part_names)
  local refs = {}
  for i, part in ipairs(part_names) do refs[i] = "&" .. part .. " as &[_]" end
  local prefix = visibility ~= "" and (visibility .. " ") or ""
  -- clippy's large_const_arrays fires above 16 KiB; the item is only indexed by reference.
  local bytes = (kind.base == "u128" and 16 or 8)
  for _, size in ipairs(sizes) do bytes = bytes * size end
  if bytes > 16384 then prefix = "#[allow(clippy::large_const_arrays)]\n" .. prefix end
  return string.format(
    "%sconst %s: %s = join(&[%s]);",
    prefix,
    name,
    M.type_of(kind.base, sizes),
    table.concat(refs, ", ")
  )
end

return M

-- Reading the tables of CORE-MATH's C: a tokenizer, a parser for the brace
-- initializers of its arrays, and the exact conversion of its numeric literals.
--
-- Only what the tables use is accepted: nested braces, designated fields
-- (`.hi = 0x1`), calls such as `U128(hi, lo)`, and numbers with an optional
-- sign. Anything else (an operator, a macro name, a preprocessor line inside
-- an initializer) is an error, never a guess.

local ffi = require("ffi")
local bit = require("bit")

local M = {}

-- comment_lines(text, block): the lines of a comment's text, without its
-- delimiters and the leading `*` of a block comment's lines.
local function comment_lines(text, block)
  local lines = {}
  if block then text = text:gsub("^/%*+", ""):gsub("%*+/$", "") else text = text:gsub("^//+", "") end
  for line in (text .. "\n"):gmatch("(.-)\n") do
    line = line:gsub("^%s*%*+ ?", ""):gsub("^%s+", ""):gsub("%s+$", "")
    if line ~= "" then lines[#lines + 1] = line end
  end
  return lines
end

-- tokenize(text): the tokens of C source text, preprocessor lines dropped.
-- Each token is {t = kind, v = text, line = n}, kind being "num", "id" or
-- "p" (punctuation). The comments before a token are kept on it, in
-- `comments`: {lines = {...}, inline = true} with `inline` when the comment
-- starts on the line of the token before it (a trailing comment).
function M.tokenize(text)
  local tokens, pos, line, n = {}, 1, 1, #text
  -- The `#define NAME number` lines, in order, so that an array declared with
  -- such a name (`exceptions[EXCEPTIONS][2]`) has its size.
  tokens.defines = {}
  local pending, last_line = {}, 0
  local function push(kind, value)
    tokens[#tokens + 1] = { t = kind, v = value, line = line, comments = pending }
    pending, last_line = {}, line
  end
  local function comment(body, block)
    local lines = comment_lines(body, block)
    if #lines > 0 then pending[#pending + 1] = { lines = lines, inline = (line == last_line) } end
  end
  local at_line_start = true
  while pos <= n do
    local c = text:sub(pos, pos)
    if c == "\n" then
      line, pos, at_line_start = line + 1, pos + 1, true
    elseif c:match("%s") then
      pos = pos + 1
    elseif text:sub(pos, pos + 1) == "//" then
      local stop = (text:find("\n", pos, true) or n + 1)
      comment(text:sub(pos, stop - 1), false)
      pos = stop
    elseif text:sub(pos, pos + 1) == "/*" then
      local close = text:find("*/", pos + 2, true)
      assert(close, "unterminated comment at line " .. line)
      comment(text:sub(pos, close + 1), true)
      for _ in text:sub(pos, close):gmatch("\n") do line = line + 1 end
      pos = close + 2
    elseif c == "#" and at_line_start then
      -- A preprocessor line, with its continuation lines.
      while true do
        local eol = text:find("\n", pos, true) or n + 1
        local name, value = text:sub(pos, eol - 1):match("^#%s*define%s+([%a_][%w_]*)%s+(%d+)%s*$")
        if name then tokens.defines[#tokens.defines + 1] = { name = name, value = tonumber(value), line = line } end
        local continued = text:sub(pos, eol - 1):match("\\%s*$")
        pos = eol + 1
        line = line + 1
        if not continued or pos > n then break end
      end
    else
      at_line_start = false
      local s, e = text:find("^0[xX][%x%.]*[pP][%+%-]?%d+[fFlL]?", pos)
      if not s then s, e = text:find("^0[xX][%x%.]+[uUlL]*", pos) end
      if not s then s, e = text:find("^%d+%.?%d*[eE][%+%-]?%d+[fFlL]?", pos) end
      if not s then s, e = text:find("^%.%d+[eE][%+%-]?%d+[fFlL]?", pos) end
      if not s then s, e = text:find("^%d+%.%d*[fFlL]?", pos) end
      if not s then s, e = text:find("^%.%d+[fFlL]?", pos) end
      if not s then s, e = text:find("^%d+[uUlL]*", pos) end
      if s then
        push("num", text:sub(s, e))
        pos = e + 1
      else
        s, e = text:find("^[%a_][%w_]*", pos)
        if s then
          push("id", text:sub(s, e))
          pos = e + 1
        else
          push("p", c)
          pos = pos + 1
        end
      end
    end
  end
  return tokens
end

-- Numeric literals ----------------------------------------------------------

local U64 = ffi.typeof("uint64_t")

-- strip(text): the literal without its integer or floating suffix.
local function strip(text)
  if text:match("^0[xX]") and not text:find("[pP]") then return (text:gsub("[uUlL]+$", "")) end
  if text:find("[%.eEpP]") then return (text:gsub("[fFlL]$", "")) end
  return (text:gsub("[uUlL]+$", ""))
end

-- is_float(text): whether the C literal has type double (or float).
function M.is_float(text)
  local s = strip(text)
  if s:match("^0[xX]") then return s:find("[pP]") ~= nil end
  return s:find("[%.eE]") ~= nil
end

-- hex_float_bits(text): the IEEE binary64 bits of a hexadecimal floating
-- literal as a uint64_t, by integer arithmetic only. A literal with more than
-- 53 significant bits is rounded to nearest, ties to even, as a C compiler
-- does (the digits beyond 64 bits only make the value inexact: a sticky bit);
-- a result in the subnormal range must be exact.
local function hex_float_bits(text)
  local int, frac, exp = text:match("^0[xX](%x*)%.?(%x*)[pP]([%+%-]?%d+)$")
  if not int then error("malformed hexadecimal float " .. text) end
  if not text:find("%.") then frac = "" end
  local digits = (int .. frac):gsub("^0+", "")
  local mantissa = 0ULL
  local dropped, sticky = 0, false
  for i = 1, #digits do
    local digit = tonumber(digits:sub(i, i), 16)
    if bit.rshift(mantissa, 60) ~= 0ULL then
      -- Beyond 64 bits: only whether any lower digit is nonzero matters.
      dropped = dropped + 1
      if digit ~= 0 then sticky = true end
    else
      mantissa = bit.bor(bit.lshift(mantissa, 4), digit)
    end
  end
  if mantissa == 0ULL then return 0ULL end
  local exp2 = tonumber(exp) - 4 * #frac + 4 * dropped
  local high = 63
  while bit.band(bit.rshift(mantissa, high), 1ULL) == 0ULL do high = high - 1 end
  local E = high + exp2
  if E > 1023 then error("hexadecimal float out of range: " .. text) end
  if E >= -1022 then
    local m
    if high > 52 then
      local lost = high - 52
      local remainder = bit.band(mantissa, bit.lshift(1ULL, lost) - 1ULL)
      local half = bit.lshift(1ULL, lost - 1)
      m = bit.rshift(mantissa, lost)
      if remainder > half or (remainder == half and (sticky or bit.band(m, 1ULL) ~= 0ULL)) then
        m = m + 1ULL
        if m == bit.lshift(1ULL, 53) then
          m = bit.lshift(1ULL, 52)
          E = E + 1
          if E > 1023 then error("hexadecimal float out of range: " .. text) end
        end
      end
    else
      if sticky then error("inexact hexadecimal float: " .. text) end
      m = bit.lshift(mantissa, 52 - high)
    end
    return bit.bor(bit.lshift(ffi.cast(U64, E + 1023), 52), bit.band(m, bit.lshift(1ULL, 52) - 1ULL))
  end
  if sticky then error("inexact subnormal hexadecimal float: " .. text) end
  local shift = exp2 + 1074
  if shift >= 0 then
    if high + shift > 51 then error("hexadecimal float out of range: " .. text) end
    return bit.lshift(mantissa, shift)
  end
  local lost = -shift
  if lost > 63 or bit.band(mantissa, bit.lshift(1ULL, lost) - 1ULL) ~= 0ULL then
    error("inexact subnormal hexadecimal float: " .. text)
  end
  return bit.rshift(mantissa, lost)
end

-- decimal_bits(text): the bits of a decimal literal as the nearest double.
-- LuaJIT parses it with its own strtod; the check compares every literal that
-- reaches here with the C compiler's value (see check_literals).
local function decimal_bits(text)
  local value = tonumber(text)
  if value == nil then error("malformed decimal literal " .. text) end
  local d = ffi.new("double[1]", value)
  return ffi.cast("uint64_t *", d)[0]
end

local SIGN = bit.lshift(1ULL, 63)

-- double_bits(text, negative): the bits of the C literal `text`, negated if
-- `negative`, converted to double the way C converts it.
function M.double_bits(text, negative)
  local s = strip(text)
  local bits
  if M.is_float(text) and s:match("^0[xX]") then
    bits = hex_float_bits(s)
  elseif M.is_float(text) then
    bits = decimal_bits(s)
  else
    local value = s:match("^0[xX]") and tonumber(s) or tonumber(s)
    if value == nil or value > 2 ^ 53 then error("integer too large for an exact double: " .. text) end
    bits = decimal_bits(string.format("%d.0", value))
    if value == 0 then negative = false end
  end
  if negative then bits = bit.bor(bits, SIGN) end
  return bits
end

-- float_bits(text, negative): the bits of the C literal `text` (negated if
-- `negative`) as a float, converted the way C converts a double constant to a
-- float: to nearest, ties to even. A literal in the normal range of float must
-- already be one (more than 24 significant bits is an error, since the table
-- would silently differ from what its author wrote); a literal below the
-- least normal float is rounded to the float grid, which is what the C
-- compiler does with a subnormal float constant (`0x1.07b712p-127` has 25
-- significant bits and is not a float).
function M.float_bits(text, negative)
  local d = M.double_bits(text, negative)
  local sign = tonumber(bit.rshift(d, 63))
  local exponent = tonumber(bit.band(bit.rshift(d, 52), 0x7ff))
  local fraction = bit.band(d, 0xfffffffffffffULL)
  if exponent == 0 and fraction == 0 then return sign * 2 ^ 31 end
  assert(exponent ~= 0 and exponent ~= 0x7ff, "a subnormal or special double is not a float table value: " .. text)
  local e = exponent - 1023
  local significand = bit.bor(fraction, bit.lshift(1ULL, 52)) -- 53 bits
  if e >= -126 and e <= 127 then
    assert(bit.band(significand, bit.lshift(1ULL, 29) - 1) == 0, "not exactly a float: " .. text)
    return sign * 2 ^ 31 + (e + 127) * 2 ^ 23 + tonumber(bit.rshift(significand, 29)) - 2 ^ 23
  end
  assert(e < -126 and e >= -151, "not representable as a float: " .. text)
  -- A subnormal float is the integer n times 2^-149; the significand has its
  -- last place at 2^(e - 52), so n is the significand shifted right by `shift`,
  -- rounded to nearest, ties to even.
  local shift = (-149) - (e - 52)
  local n = bit.rshift(significand, shift)
  local rest = bit.band(significand, bit.lshift(1ULL, shift) - 1)
  local half = bit.lshift(1ULL, shift - 1)
  if rest > half or (rest == half and bit.band(n, 1ULL) == 1ULL) then n = n + 1 end
  return sign * 2 ^ 31 + tonumber(n) -- n = 2^23 is the least normal float, whose bits are the same number
end

-- u64_value(text): the value of an integer literal as a uint64_t.
function M.u64_value(text)
  local s = strip(text)
  local hex = s:match("^0[xX](%x+)$")
  local value = U64(0)
  if hex then
    for i = 1, #hex do value = value * 16 + tonumber(hex:sub(i, i), 16) end
  else
    assert(s:match("^%d+$"), "malformed integer " .. text)
    for i = 1, #s do value = value * 10 + tonumber(s:sub(i, i)) end
  end
  return value
end

-- Initializers ----------------------------------------------------------------

-- A parsed initializer is one of
--   {kind = "list", items = {...}}
--   {kind = "struct", fields = {name = node, ...}, order = {name, ...}}
--   {kind = "call", name = "U128", args = {...}}
--   {kind = "num", text = "0x1p0", negative = false}

local Parser = {}
Parser.__index = Parser

function Parser:peek() return self.tokens[self.pos] end
function Parser:fail(message)
  local tok = self.tokens[self.pos]
  error(string.format("%s: %s (at line %d)", self.what, message, tok and tok.line or -1), 0)
end
function Parser:take(expected)
  local tok = self.tokens[self.pos]
  if not tok then self:fail("unexpected end of input") end
  if expected and tok.v ~= expected then self:fail("expected '" .. expected .. "', found '" .. tok.v .. "'") end
  self.pos = self.pos + 1
  return tok
end

function Parser:value()
  local tok = self:peek()
  if not tok then self:fail("unexpected end of input") end
  if tok.v == "{" then return self:braced() end
  if tok.t == "id" then
    self:take()
    local nxt = self:peek()
    if nxt and nxt.v == "(" then
      self:take("(")
      local args = {}
      while self:peek().v ~= ")" do
        args[#args + 1] = self:value()
        if self:peek().v == "," then self:take() end
      end
      self:take(")")
      return { kind = "call", name = tok.v, args = args }
    end
    self:fail("identifier '" .. tok.v .. "' where a constant was expected")
  end
  if tok.v == "~" then
    -- The one constant expression the tables use: `~0ull>>1`, the largest
    -- 63-bit value (the last row of asinpi's table of sines).
    self:take("~")
    local zero = self:take()
    self:take(">")
    self:take(">")
    local shift = self:take()
    if zero.t ~= "num" or tonumber((zero.v:gsub("[uUlL]+$", ""))) ~= 0 or shift.t ~= "num" or shift.v ~= "1" then
      self:fail("only ~0ull>>1 is understood")
    end
    return { kind = "num", text = "0x7fffffffffffffff", negative = false }
  end
  local negative = false
  while tok.v == "-" or tok.v == "+" do
    if tok.v == "-" then negative = not negative end
    self:take()
    tok = self:peek()
  end
  if tok.t ~= "num" then self:fail("unexpected '" .. tok.v .. "'") end
  self:take()
  return { kind = "num", text = tok.v, negative = negative }
end

-- take_comments(tok, items, lead): the comments before `tok`: a trailing
-- comment goes to the item before it, the others lead the item that follows
-- (appended to `lead`).
local function take_comments(tok, items, lead)
  for _, comment in ipairs(tok.comments or {}) do
    local last = items[#items]
    if comment.inline and last then
      last.trail = last.trail or {}
      for _, line in ipairs(comment.lines) do table.insert(last.trail, line) end
    else
      for _, line in ipairs(comment.lines) do table.insert(lead, line) end
    end
  end
end

function Parser:braced()
  self:take("{")
  local items, fields, order = {}, {}, {}
  local lead = {}
  while self:peek() and self:peek().v ~= "}" do
    local tok = self:peek()
    take_comments(tok, items, lead)
    local first = #items + 1
    if tok.v == "." then
      self:take()
      local name = self:take().v
      self:take("=")
      fields[name] = self:value()
      order[#order + 1] = name
    else
      items[first] = self:value()
      if #lead > 0 then
        items[first].lead = lead
        lead = {}
      end
    end
    if self:peek() and self:peek().v == "," then self:take() end
  end
  local closing = self:peek()
  local tail = lead
  if closing then take_comments(closing, items, tail) end
  self:take("}")
  if #order > 0 then
    assert(#items == 0, self.what .. ": designated and positional initializers mixed")
    return { kind = "struct", fields = fields, order = order }
  end
  return { kind = "list", items = items, tail = tail }
end

-- find_array(tokens, name, nth): the initializer of the `nth` declaration
-- `name[...]... = {...}` in the tokens, with its declared dimensions (nil for
-- an empty `[]`) and the line of the declaration.
function M.find_array(tokens, name, nth, what)
  local seen = 0
  for i = 1, #tokens do
    local tok = tokens[i]
    if tok.t == "id" and tok.v == name and tokens[i + 1] and tokens[i + 1].v == "[" then
      -- The dimensions of a declaration are numbers or empty; anything else
      -- (an index expression) is a use of the name, not a declaration.
      local j, dims, declaration = i + 1, {}, true
      while tokens[j] and tokens[j].v == "[" do
        local size = tokens[j + 1].v
        if tokens[j + 1].t == "id" and tokens[j + 2].v == "]" then
          -- A size written as a macro: the latest `#define` of it above the declaration.
          local name, value = size, nil
          for _, define in ipairs(tokens.defines) do
            if define.name == name and define.line < tok.line then value = define.value end
          end
          if value then size = tostring(value) end
        end
        if size == "]" then
          dims[#dims + 1] = false
          j = j + 2
        elseif tonumber(size) and tokens[j + 2].v == "]" then
          dims[#dims + 1] = tonumber(size)
          j = j + 3
        elseif tokens[j + 1].t == "id" and size:match("^[A-Z][A-Z0-9_]*$") then
          -- A dimension that is a macro, or a sum of macros and numbers
          -- (`exceptions[EXCEPTIONS][3]`, `T2[128][DEGREE+LARGE+2]`): the
          -- length of the initializer gives its value.
          local k, simple = j + 1, true
          while tokens[k] and tokens[k].v ~= "]" do
            local tk = tokens[k]
            if not ((tk.t == "id" and tk.v:match("^[A-Z][A-Z0-9_]*$")) or tk.t == "num" or tk.v == "+") then simple = false end
            k = k + 1
          end
          if not (simple and tokens[k]) then
            declaration = false
            break
          end
          dims[#dims + 1] = false
          j = k + 1
        else
          declaration = false
          break
        end
      end
      if not declaration then j = 0 end
      if tokens[j] and tokens[j].v == "=" and tokens[j + 1] and tokens[j + 1].v == "{" then
        seen = seen + 1
        if seen == nth then
          local parser = setmetatable({ tokens = tokens, pos = j + 1, what = what }, Parser)
          return parser:braced(), dims, tok.line, tokens[parser.pos - 1].line
        end
      end
    end
  end
  error(string.format("%s: array '%s' (declaration number %d) not found", what, name, nth), 0)
end

return M

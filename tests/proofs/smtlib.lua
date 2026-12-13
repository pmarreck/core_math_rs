-- smtlib.lua: what form.lua and chain.lua share, loaded with require. It reads
-- the SMT-LIB of the lemmas of tests/proofs and checks their form.
--
-- The form, and the danger it rules out: an assertion that no value of a
-- helper constant can meet for some inputs drops those inputs from the query
-- without a word, and the solvers' unsat then says nothing of them. So the
-- definitions (the text before the line "; claim") may hold only
-- declarations, definitions (define-fun, a function of what is declared before
-- it), and bindings of a helper to the bits of a double or of a binary128:
--
--   (assert (= ((_ to_fp 11 53) NAME) TERM))
--   (assert (=> COND (= ((_ to_fp 11 53) NAME) TERM)))
--   (assert (= ((_ to_fp 15 113) NAME) TERM))
--   (assert (=> COND (= ((_ to_fp 15 113) NAME) TERM)))
--
-- with NAME a declared (_ BitVec 64), or (_ BitVec 128) for binary128, bound
-- once, and neither COND nor TERM depending on NAME (through definitions or
-- other bindings). Every value of Float64 is to_fp of some 64-bit vector, and
-- every value of (_ FloatingPoint 15 113) of some 128-bit vector (SMT-LIB's
-- FloatingPoints theory decodes the IEEE 754 interchange formats, NaN
-- included), so a value of NAME exists for every input; with no cycle among the
-- bindings, values of all the helpers exist together. The definitions
-- therefore hold for every value of the arguments, the declared constants no
-- binding names, which come first (the vectors fix them in order).
--
-- The claim (after the line "; claim") is hypotheses, asserted terms that
-- restrict the inputs where they are visible, then the negation of the claim,
-- (assert (not ...)), then (check-sat). lemma.sh checks that the hypotheses
-- hold for some input; the controls, that the claim is not true of anything.
local M = {}

-- S-expressions: a list is a table, an atom a string (quoted text kept as is).
function M.parse(source, fail)
  local forms, stack, i, n = {}, {}, 1, #source
  local function add(x)
    if #stack == 0 then forms[#forms + 1] = x else local top = stack[#stack]; top[#top + 1] = x end
  end
  while i <= n do
    local ch = source:sub(i, i)
    if ch:match("%s") then
      i = i + 1
    elseif ch == ";" then
      i = (source:find("\n", i, true) or n) + 1
    elseif ch == "(" then
      stack[#stack + 1] = {}
      i = i + 1
    elseif ch == ")" then
      if #stack == 0 then fail("an unmatched ')'") end
      local list = table.remove(stack)
      add(list)
      i = i + 1
    elseif ch == '"' then
      local j = i + 1
      while true do
        local q = source:find('"', j, true)
        if not q then fail("an unterminated string") end
        if source:sub(q + 1, q + 1) == '"' then j = q + 2 else j = q; break end
      end
      add(source:sub(i, j))
      i = j + 1
    elseif ch == "|" then
      local q = source:find("|", i + 1, true)
      if not q then fail("an unterminated |symbol|") end
      add(source:sub(i, q))
      i = q + 1
    else
      local j = i
      while j <= n and not source:sub(j, j):match('[%s();"|]') do j = j + 1 end
      add(source:sub(i, j - 1))
      i = j
    end
  end
  if #stack > 0 then fail("an unclosed '('") end
  return forms
end

function M.show(x)
  if type(x) == "string" then return x end
  local parts = {}
  for k, y in ipairs(x) do parts[k] = M.show(y) end
  return "(" .. table.concat(parts, " ") .. ")"
end

-- The atoms of a term, into the set seen.
function M.atoms(x, seen)
  if type(x) == "string" then
    seen[x] = true
  else
    for _, y in ipairs(x) do M.atoms(y, seen) end
  end
  return seen
end

-- The text of a file.
function M.read(path)
  local file = assert(io.open(path, "r"))
  local text = file:read("*a")
  file:close()
  return text
end

-- The format a binding converts its helper to, and the helper's sort.
local bound_formats = {
  ["(_ to_fp 11 53)"] = "(_ BitVec 64)",
  ["(_ to_fp 15 113)"] = "(_ BitVec 128)",
}

-- lemma(TEXT, FAIL): checks that TEXT is a lemma in the form above (FAIL(WHY)
-- otherwise, which must not return) and returns its parts:
--   definitions  the commands before "; claim", parsed
--   arguments    the declared constants no binding names, in order
--   helpers      the bound ones, in order
--   sorts        the sort of each declared constant, as text
--   defined      the set of names a define-fun defines
--   hypotheses   the asserted terms of the claim before the last
--   negated      the claim itself: the term the last assertion negates
function M.lemma(text, fail)
  -- The text before and after the line "; claim" (exactly one).
  local before, after, marks = {}, {}, 0
  for line in (text .. "\n"):gmatch("(.-)\n") do
    if line:match("^; claim") then
      marks = marks + 1
    elseif marks == 0 then
      before[#before + 1] = line
    else
      after[#after + 1] = line
    end
  end
  if marks ~= 1 then fail("needs exactly one line '; claim', has " .. marks) end

  for _, part in ipairs({before, after}) do
    for name in pairs(M.atoms(M.parse(table.concat(part, "\n"), fail), {})) do
      if name == "forall" or name == "exists" then fail("a quantifier") end
    end
  end

  local definitions = M.parse(table.concat(before, "\n"), fail)
  local claim = M.parse(table.concat(after, "\n"), fail)

  local declared, order, sorts, defined, bindings = {}, {}, {}, {}, {}
  local function fresh(name)
    if type(name) ~= "string" then fail("a declaration without a name") end
    if declared[name] or defined[name] then fail(name .. " declared or defined twice") end
  end
  -- The constants a term depends on: its atoms, through the definitions.
  local function depends(term)
    local result, todo = {}, {}
    for a in pairs(M.atoms(term, {})) do todo[#todo + 1] = a end
    while #todo > 0 do
      local a = table.remove(todo)
      if not result[a] then
        result[a] = true
        if defined[a] then for b in pairs(defined[a]) do todo[#todo + 1] = b end end
      end
    end
    return result
  end
  -- (= ((_ to_fp E S) NAME) TERM): NAME, TERM and the sort NAME must have, or nil
  local function binding(x)
    if type(x) ~= "table" or #x ~= 3 or x[1] ~= "=" then return nil end
    local to_fp, term = x[2], x[3]
    if type(to_fp) ~= "table" or #to_fp ~= 2 or type(to_fp[2]) ~= "string" then return nil end
    local sort = bound_formats[M.show(to_fp[1])]
    if not sort then return nil end
    return to_fp[2], term, sort
  end

  for _, form in ipairs(definitions) do
    local head = type(form) == "table" and form[1]
    if head == "set-logic" then
      if not tostring(form[2]):match("^QF_") then fail("a logic with quantifiers: " .. M.show(form)) end
    elseif head == "set-option" or head == "set-info" then
      -- no effect on what is true
    elseif head == "declare-const" then
      fresh(form[2])
      if #form ~= 3 then fail("a malformed declaration: " .. M.show(form)) end
      declared[form[2]] = true
      order[#order + 1] = form[2]
      sorts[form[2]] = M.show(form[3])
    elseif head == "define-fun" then
      fresh(form[2])
      if #form ~= 5 or type(form[3]) ~= "table" then fail("a malformed definition: " .. M.show(form)) end
      local refs = M.atoms(form[5], {})
      for _, parameter in ipairs(form[3]) do
        if type(parameter) == "table" then refs[parameter[1]] = nil end
      end
      defined[form[2]] = refs
    elseif head == "assert" then
      local body, condition = form[2], nil
      if type(body) == "table" and body[1] == "=>" and #body == 3 then condition, body = body[2], body[3] end
      local name, term, sort = binding(body)
      if not name then
        fail("an assertion before the claim that does not bind a helper to the bits of a double or a binary128: "
          .. M.show(form))
      end
      if not declared[name] then fail("a binding of " .. name .. ", not a declared constant") end
      if sorts[name] ~= sort then fail("a binding of " .. name .. ", not a " .. sort) end
      if bindings[name] then fail(name .. " bound twice") end
      local deps = depends(term)
      if condition then for a in pairs(depends(condition)) do deps[a] = true end end
      if deps[name] then fail("the binding of " .. name .. " depends on " .. name) end
      bindings[name] = deps
    else
      fail("before the claim, a command that is not a declaration, a definition or a binding: " .. M.show(form))
    end
  end

  -- No cycle among the bindings: a helper's binding depends on helpers bound
  -- without it.
  local state = {}
  local function visit(name)
    if state[name] == "done" then return end
    if state[name] == "open" then fail("the bindings of the helpers depend on each other, through " .. name) end
    state[name] = "open"
    for dep in pairs(bindings[name]) do
      if bindings[dep] then visit(dep) end
    end
    state[name] = "done"
  end
  for name in pairs(bindings) do visit(name) end

  local arguments, helpers = {}, {}
  for _, name in ipairs(order) do
    if bindings[name] then
      helpers[#helpers + 1] = name
    else
      if #helpers > 0 then fail("the argument " .. name .. " declared after the helper " .. helpers[1]) end
      arguments[#arguments + 1] = name
    end
  end
  if #arguments == 0 then fail("no argument") end

  -- The claim: hypotheses, the negation of the claim, (check-sat).
  local asserts, checks = {}, 0
  for k, form in ipairs(claim) do
    local head = type(form) == "table" and form[1]
    if head == "assert" and #form == 2 then
      if checks > 0 then fail("an assertion after (check-sat)") end
      asserts[#asserts + 1] = form[2]
    elseif head == "check-sat" and #form == 1 then
      checks = checks + 1
    elseif head == "exit" and #form == 1 and k == #claim then
      -- the end
    else
      fail("after the claim, a command that is not an assertion or (check-sat): " .. M.show(form))
    end
  end
  if checks ~= 1 then fail("needs exactly one (check-sat) after the claim, has " .. checks) end
  if #asserts == 0 then fail("no claim") end
  local negation = asserts[#asserts]
  if type(negation) ~= "table" or negation[1] ~= "not" or #negation ~= 2 then
    fail("the last assertion is not the negation of the claim, (assert (not ...)): " .. M.show(negation))
  end
  local hypotheses = {}
  for k = 1, #asserts - 1 do hypotheses[k] = asserts[k] end
  local names = {}
  for name in pairs(defined) do names[name] = true end
  return {
    definitions = definitions,
    arguments = arguments,
    helpers = helpers,
    sorts = sorts,
    defined = names,
    hypotheses = hypotheses,
    negated = negation[2],
  }
end

return M

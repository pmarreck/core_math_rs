-- chain.lua GOAL NAME=FILE...: the glue query of a lemma of tests/proofs that
-- follows from other lemmas (GOAL, whose text is the file GOAL), printed on
-- stdout. Each other lemma it names is NAME, whose text is FILE. On a lemma
-- the glue cannot be built for it prints "chain GOAL: WHY" on stderr and exits 1.
--
-- chain.lua --graph DIR: checks the lines "; by" of every lemma DIR/*.smt2 (the
-- names of the files on stdin, one per line): each names a lemma of DIR, and no
-- lemma follows from itself through them. Prints the lemmas that some other
-- lemma names, one per line.
--
-- A lemma too hard to solve whole may be proven from lemmas proven on their own
-- (by lemma.sh, each in its own step), one line for each use of one:
--
--   ; by NAME ((ARGUMENT TERM) ...)
--
-- which gives a TERM of GOAL for each argument of NAME (its declared constants
-- that no binding names; every one of them, once). NAME's claim then holds at
-- those terms: for every value of its arguments and helpers that meets its
-- bindings, its hypotheses imply its claim. The glue query is GOAL with those
-- facts asserted before its claim. If it is unsat, GOAL's claim follows from
-- theirs: for every input of GOAL, values of each NAME's helpers that meet its
-- bindings exist (the form smtlib.lua checks guarantees them for every value
-- of NAME's arguments, so for these terms too), and at them every fact holds.
--
-- Each use of a lemma is renamed apart (its names get the prefix NAME.K., K
-- counting its uses), so that two lemmas meet only where the terms of the "by"
-- lines and the functions below make them meet, and the solvers check that
-- they do: a value that one lemma concludes about and another uses, defined
-- differently in each, leaves the glue sat.
--
-- The functions named on a line
--
--   ; opaque NAME...
--
-- are uninterpreted in the glue: declared with the parameters and result of
-- GOAL's definition of them, without the definition. Every lemma the glue uses
-- that defines one must define it exactly as GOAL does (the same text up to
-- spaces and line breaks), and none of them is renamed. This keeps out of the
-- glue what a solver cannot relate, such as two multipliers of the same
-- operands; the lemmas relate them. Leaving a function uninterpreted is sound
-- for unsat: any input where the glue with the definition is sat is one where
-- the glue without it is sat too, with the function interpreted as defined.
package.path = (arg[0]:match("^(.*/)") or "./") .. "?.lua;" .. package.path
local smtlib = require("smtlib")
local show, parse = smtlib.show, smtlib.parse

local function lines_of(text)
  local result = {}
  for line in (text .. "\n"):gmatch("(.-)\n") do result[#result + 1] = line end
  return result
end

-- The lemmas a lemma's lines "; by" name, in order of first use.
local function used_names(text)
  local names, seen = {}, {}
  for _, line in ipairs(lines_of(text)) do
    local name = line:match("^; by ([%w_%-]+)")
    if name and not seen[name] then
      seen[name] = true
      names[#names + 1] = name
    end
  end
  return names
end

if arg[1] == "--graph" then
  local dir = assert(arg[2], "usage: chain.lua --graph DIR")
  local function fail(why)
    io.stderr:write("chains ", dir, ": ", why, "\n")
    os.exit(1)
  end
  local uses, all = {}, {}
  for file in io.lines() do
    local name = file:match("([^/]+)%.smt2$")
    if name then
      all[#all + 1] = name
      uses[name] = used_names(smtlib.read(dir .. "/" .. name .. ".smt2"))
    end
  end
  local named = {}
  for _, name in ipairs(all) do
    for _, used in ipairs(uses[name]) do
      if not uses[used] then fail(name .. " follows from " .. used .. ", which is not a lemma of " .. dir) end
      named[used] = true
    end
  end
  local state = {}
  local function visit(name, path)
    if state[name] == "done" then return end
    if state[name] == "open" then fail("a lemma follows from itself: " .. path .. name) end
    state[name] = "open"
    for _, used in ipairs(uses[name]) do visit(used, path .. name .. " by ") end
    state[name] = "done"
  end
  for _, name in ipairs(all) do visit(name, "") end
  table.sort(all)
  for _, name in ipairs(all) do
    if named[name] then print(name) end
  end
  os.exit(0)
end

local goal_path = assert(arg[1], "usage: chain.lua GOAL NAME=FILE...")
local function fail(why)
  io.stderr:write("chain ", goal_path, ": ", why, "\n")
  os.exit(1)
end

local files = {}
for k = 2, #arg do
  local name, file = arg[k]:match("^([%w_%-]+)=(.+)$")
  if not name then fail("an argument that is not NAME=FILE: " .. arg[k]) end
  files[name] = file
end

local goal_text = smtlib.read(goal_path)
local goal = smtlib.lemma(goal_text, function(why) fail("not in the form: " .. why) end)

-- The goal's names: no dot, so that no renamed name (NAME.K.X) can be one.
local goal_names = {}
for _, form in ipairs(goal.definitions) do
  if type(form) == "table" and (form[1] == "declare-const" or form[1] == "define-fun") then
    if form[2]:find(".", 1, true) then fail("a name with a dot: " .. form[2]) end
    goal_names[form[2]] = form
  end
end

-- The opaque functions: defined in the goal by define-fun.
local opaque, opaque_order = {}, {}
for _, line in ipairs(lines_of(goal_text)) do
  local list = line:match("^; opaque (.*)$")
  if list then
    for name in list:gmatch("%S+") do
      local form = goal_names[name]
      if not form or form[1] ~= "define-fun" then fail("the opaque function " .. name .. " is not defined by define-fun") end
      if opaque[name] then fail("the opaque function " .. name .. " named twice") end
      opaque[name] = show(form)
      opaque_order[#opaque_order + 1] = name
    end
  end
end

-- free(X, BOUND, OUT): the names X uses that BOUND does not bind locally.
local function free(x, bound, out)
  if type(x) == "string" then
    if not bound[x] then out[x] = true end
  elseif x[1] == "_" then
    return out
  elseif x[1] == "let" and #x == 3 and type(x[2]) == "table" then
    local inner = setmetatable({}, {__index = bound})
    for _, pair in ipairs(x[2]) do
      free(pair[2], bound, out)
      inner[pair[1]] = true
    end
    free(x[3], inner, out)
  else
    for _, y in ipairs(x) do free(y, bound, out) end
  end
  return out
end

-- An opaque function's definition may name only its parameters, SMT-LIB's own
-- symbols and other opaque functions. Were it to name another definition, two
-- lemmas could define that one differently and give the same text two
-- meanings, one function in the glue.
local function closed(form, defined, where)
  local parameters = {}
  for _, parameter in ipairs(form[3]) do parameters[parameter[1]] = true end
  for name in pairs(free(form[5], parameters, {})) do
    if defined[name] and not opaque[name] then
      fail(where .. ": the opaque function " .. form[2] .. " names " .. name .. ", which is not opaque")
    end
  end
end
for _, name in ipairs(opaque_order) do closed(goal_names[name], goal_names, "the goal") end

-- The uses: "; by NAME BINDINGS".
local uses = {}
for _, line in ipairs(lines_of(goal_text)) do
  if line:match("^; by ") then
    local name, rest = line:match("^; by ([%w_%-]+) (.+)$")
    if not name then fail("a line '; by' without NAME ((ARGUMENT TERM) ...): " .. line) end
    local forms = parse(rest, function(why) fail("the line of " .. name .. ": " .. why) end)
    if #forms ~= 1 or type(forms[1]) ~= "table" then fail("the line of " .. name .. ": not ((ARGUMENT TERM) ...)") end
    local bindings = {}
    for _, pair in ipairs(forms[1]) do
      if type(pair) ~= "table" or #pair ~= 2 or type(pair[1]) ~= "string" then
        fail("the line of " .. name .. ": a binding that is not (ARGUMENT TERM): " .. show(pair))
      end
      if bindings[pair[1]] then fail("the line of " .. name .. ": " .. pair[1] .. " given twice") end
      bindings[pair[1]] = pair[2]
    end
    uses[#uses + 1] = {name = name, bindings = bindings}
  end
end
if #uses == 0 then fail("no line '; by'") end

-- rename(X, MAP, BOUND): X with each name of MAP not bound locally replaced.
local function rename(x, map, bound)
  if type(x) == "string" then
    if map[x] and not bound[x] then return map[x] end
    return x
  end
  if x[1] == "_" then return x end
  if x[1] == "let" and #x == 3 and type(x[2]) == "table" then
    local inner, pairs_out = setmetatable({}, {__index = bound}), {}
    for k, pair in ipairs(x[2]) do
      pairs_out[k] = {pair[1], rename(pair[2], map, bound)}
      inner[pair[1]] = true
    end
    return {"let", pairs_out, rename(x[3], map, inner)}
  end
  local result = {}
  for k, y in ipairs(x) do result[k] = rename(y, map, bound) end
  return result
end

local out = {}
local function emit(text) out[#out + 1] = text end

emit("; the glue of " .. goal_path:match("[^/]*$") .. " (chain.lua)")
emit("(set-logic QF_UFBVFP)")
for _, name in ipairs(opaque_order) do
  local form = goal_names[name]
  local sorts = {}
  for k, parameter in ipairs(form[3]) do sorts[k] = show(parameter[2]) end
  emit("; opaque: " .. name)
  emit("(declare-fun " .. name .. " (" .. table.concat(sorts, " ") .. ") " .. show(form[4]) .. ")")
end
emit("; " .. goal_path:match("[^/]*$") .. ": its definitions")
for _, form in ipairs(goal.definitions) do
  local head = form[1]
  if head ~= "set-logic" and not (head == "define-fun" and opaque[form[2]]) then emit(show(form)) end
end

local count = {}
for _, use in ipairs(uses) do
  local name = use.name
  local file = files[name]
  if not file then fail("no file given for " .. name) end
  local lemma = smtlib.lemma(smtlib.read(file), function(why) fail(name .. " is not in the form: " .. why) end)
  count[name] = (count[name] or 0) + 1
  local prefix = name .. "." .. count[name] .. "."
  local map = {}
  for _, form in ipairs(lemma.definitions) do
    local head = form[1]
    if head == "declare-const" or head == "define-fun" then
      local own = form[2]
      if opaque[own] then
        if head ~= "define-fun" or show(form) ~= opaque[own] then
          fail(name .. " defines the opaque function " .. own .. " differently: " .. show(form))
        end
        local names = {}
        for k in pairs(lemma.defined) do names[k] = true end
        for k in pairs(lemma.sorts) do names[k] = true end
        closed(form, names, name)
      else
        map[own] = prefix .. own
      end
    end
  end
  for _, argument in ipairs(lemma.arguments) do
    if not use.bindings[argument] then fail("the line of " .. name .. " gives no term for its argument " .. argument) end
  end
  local arguments = {}
  for _, argument in ipairs(lemma.arguments) do arguments[argument] = true end
  for argument in pairs(use.bindings) do
    if not arguments[argument] then fail("the line of " .. name .. " gives a term for " .. argument .. ", not one of its arguments") end
  end
  emit("; " .. name .. ", use " .. count[name] .. ": its arguments, definitions and bindings")
  for _, form in ipairs(lemma.definitions) do
    local head = form[1]
    if head == "declare-const" and arguments[form[2]] then
      emit("(define-fun " .. map[form[2]] .. " () " .. show(form[3]) .. " " .. show(use.bindings[form[2]]) .. ")")
    elseif head == "declare-const" then
      emit(show({"declare-const", map[form[2]], form[3]}))
    elseif head == "define-fun" and not opaque[form[2]] then
      local bound = {}
      for _, parameter in ipairs(form[3]) do bound[parameter[1]] = true end
      emit(show({"define-fun", map[form[2]], form[3], form[4], rename(form[5], map, bound)}))
    elseif head == "assert" then
      emit(show({"assert", rename(form[2], map, {})}))
    end
  end
  local hypotheses = {}
  for _, hypothesis in ipairs(lemma.hypotheses) do hypotheses[#hypotheses + 1] = rename(hypothesis, map, {}) end
  -- Its hypotheses imply its claim; SMT-LIB's and takes two terms or more.
  local fact = rename(lemma.negated, map, {})
  if #hypotheses == 1 then
    fact = {"=>", hypotheses[1], fact}
  elseif #hypotheses > 1 then
    table.insert(hypotheses, 1, "and")
    fact = {"=>", hypotheses, fact}
  end
  emit("; " .. name .. ", use " .. count[name] .. ": its claim")
  emit(show({"assert", fact}))
end

emit("; " .. goal_path:match("[^/]*$") .. ": its claim")
for _, hypothesis in ipairs(goal.hypotheses) do emit(show({"assert", hypothesis})) end
emit(show({"assert", {"not", goal.negated}}))
emit("(check-sat)")
print(table.concat(out, "\n"))

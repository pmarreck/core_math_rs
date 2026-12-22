-- The direct proof runs into a large bit-blast. Compare the optimized
-- sum with the proven hand model under a *weaker* arithmetic theory.
-- The same two schemas produce the IEEE obligations and their instances
-- in the abstract query. Replacing abstract functions by the IEEE ones in
-- any concrete counterexample supplies a model of the abstract query.
local mode, path, hand, directory = ...
local rounding = assert(({upward="RTP",downward="RTN",towardzero="RTZ"})[mode])
local function read(p)
  local file = assert(io.open(p))
  local text = file:read("*a")
  file:close()
  return text
end
local function write(name,query)
  local file = assert(io.open(directory.."/"..name..".smt2","w"))
  assert(file:write(query))
  assert(file:close())
end

local function propagate(x,y)
  return "(=> (or (fp.isNaN "..x..") (fp.isNaN "..y..")) (fp.isNaN (fp.add RNE "..x.." "..y..")))"
end
local function compare(x,y)
  local function sign(rel)
    local difference = "(fp.sub RNE "..x.." "..y..")"
    return "(= ("..rel.." "..difference.." (_ +zero 11 53)) ("..rel.." "..x.." "..y.."))"
  end
  return "(and "..sign("fp.gt").." "..sign("fp.lt")..")"
end
if mode=="upward" then
  write("sum_facts", table.concat({
    "(set-logic QF_BVFP)", "(declare-const x Float64)", "(declare-const y Float64)",
    "(assert (not (and "..propagate("x","y").." "..compare("x","y")..")))",
    "(check-sat)", ""
  },"\n"))
end

local query = read(path)
local prefix,negative = query:match("^(.*)\n(%(assert [^\n]+%))\n%(check%-sat%)%s*$")
assert(prefix and negative,"missing counterexample")
-- Lift every RNE addition and subtraction in BOTH models. Leave all
-- floating-point comparisons, bit operations, and poison checks intact.
local function abstract(extra)
  local text = prefix.."\n"..extra.."\n"..negative.."\n(check-sat)\n"
  text = text:gsub("%(set%-logic QF_BVFP%)", [[(set-logic QF_UFBVFP)
(declare-fun add (Float64 Float64) Float64)
(declare-fun sub (Float64 Float64) Float64)]])
  return (text:gsub("%(fp%.add RNE ","(add "):gsub("%(fp%.sub RNE ","(sub "))
end
local rule = "(assert "..compare("small","(fp.sub RNE s big)")..")"
local nan = "(assert "..propagate("a","b")..")"
write("sum_"..mode..".abstract",abstract(rule.."\n"..nan))
if mode=="downward" then
  -- Without propagation an abstract sum can be +0 on a negative NaN.
  -- LLVM observes the sign bit there, whereas fp.isNegative(NaN) is false.
  write("sum_missing_nan",abstract(rule))
end

-- Check the last implication with the actual claims. No separate copy
-- of the translated result, the hand result, or the mismatch predicate.
local model = read(hand)
local hand_claim = "(assert (not (= result (fp.add "..rounding.." a b))))"
assert(model:find(hand_claim,1,true),"unexpected hand claim")
local actual = read(directory.."/sum_"..mode..".smt2")
local body, goal = actual:match("^(.*)\n(%(assert [^\n]+%))\n%(check%-sat%)%s*$")
assert(goal and prefix:sub(1,#body)==body,"implementation differs")
local function negate(assertion)
  return "(assert (not "..assert(assertion:match("^%(assert (.*)%)$")).."))"
end
write("sum_"..mode..".join",table.concat({prefix,negate(hand_claim),negate(negative),goal,"(check-sat)",""},"\n"))

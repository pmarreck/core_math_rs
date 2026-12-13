-- form.lua LEMMA: checks that a lemma of tests/proofs is in the form whose unsat
-- covers every input its claim names (smtlib.lua states the form and why), and
-- prints its parts for the scripts that solve it: a line "arguments NAME...", a
-- line "helpers NAME..." and a line "hypothesis TERM" for each hypothesis. On a
-- lemma not in that form it prints "form LEMMA: WHY" on stderr and exits 1.
package.path = (arg[0]:match("^(.*/)") or "./") .. "?.lua;" .. package.path
local smtlib = require("smtlib")
local path = assert(arg[1], "usage: form.lua LEMMA")

local function fail(why)
  io.stderr:write("form ", path, ": ", why, "\n")
  os.exit(1)
end

local lemma = smtlib.lemma(smtlib.read(path), fail)
print("arguments " .. table.concat(lemma.arguments, " "))
print("helpers " .. table.concat(lemma.helpers, " "))
for _, hypothesis in ipairs(lemma.hypotheses) do print("hypothesis " .. smtlib.show(hypothesis)) end

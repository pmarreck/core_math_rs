-- The optimizer keeps round_scaled in a separate function. Accept only a
-- forwarding wrapper that passes each argument unchanged and returns the pair.
local parameters = "i1 noundef zeroext %%negative, i128 noundef %%m, i64 noundef %%e"
local function target(file,symbol)
  local state,callee,reg
  for line in io.lines(file) do
    if line:match("^define .*"..symbol.."%(") then
      assert(not state and line:match("^define { double, i8 } "..symbol.."%("..parameters.."%) unnamed_addr #%d+ !guid !%d+ {$"),line)
      state="start"
    elseif state and state~="done" and not line:match("^;") then
      if state=="start" then
        assert(line=="start:")
        state="call"
      elseif state=="call" then
        if not line:find("tail call fastcc",1,true) then
          return symbol,"{ double, i8 } "..symbol.."%("..parameters.."%)"
        end
        reg,callee = line:match("^  (%%%S+) = tail call fastcc { double, i8 } (@_R[%w_]+)%("..parameters.."%)$")
        assert(callee,line)
        state="ret"
      elseif state=="ret" then
        assert(line=="  ret { double, i8 } "..reg,line)
        state="end"
      else
        assert(line=="}",line)
        state="done"
      end
    end
  end
  assert(state=="done")
  return callee,"internal fastcc { double, i8 } "..callee.."%("..parameters.."%)"
end
local function specification(rounding)
  local magnitude = "(fp.mul RNE ((_ to_fp_unsigned 15 129) RNE m) (fp #b0 ((_ extract 14 0) (bvadd e (_ bv16383 64))) (_ bv0 128)))"
  return "(let ((v "..magnitude..")) ((_ to_fp 11 53) "..rounding.." (ite (= ((_ extract 0 0) nb) #b1) (fp.neg v) v)))"
end
return {target=target, specification=specification}

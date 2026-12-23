-- Specialize only the known binary64 encodings in this DAG to e3p3.
-- Reject any new constants until their interpretation is reviewed.
local function specialize(lines)
  local masks = {
    ["0000000000000000"]=0, ["8000000000000000"]=32,
    ["7fffffffffffffff"]=31, ["7ff0000000000000"]=28, ["fff0000000000000"]=60,
    ["7fefffffffffffff"]=27, ["ffefffffffffffff"]=59,
  }
  local ints = {
    ["0"]=0, ["1"]=1, ["63"]=5, ["64"]=6, ["9218868437227405312"]=28,
    ["9218868437227405311"]=27, ["4503599627370497"]=5,
    ["9223372036854775807"]=31,
  }
  for i,line in ipairs(lines) do
    line = line:gsub("BitVec 64", "BitVec 6"):gsub("to_fp 11 53", "to_fp 3 3"):gsub("sign_extend 63", "sign_extend 5")
    line = line:gsub("#x(%x+)", function(h)
      return "(_ bv" .. assert(masks[h:lower()],h) .. " 6)"
    end)
    lines[i] = line:gsub("bv(%d+) 64%)", function(n)
      return "bv" .. assert(ints[n],n) .. " 6)"
    end)
  end
end

return function(lines, file, wrong)
  local count = 0
  for line in io.lines(file) do
    local a,b,c = line:match("^([01]+) ([01]+) ([01]+)$")
    assert(a and #a==6 and #b==6 and #c==6 and tonumber(a..b,2)==count, line)
    count = count + 1
    lines[#lines+1] = "(push 1)"
    lines[#lines+1] = "(assert (= ab #b"..a.."))"
    lines[#lines+1] = "(assert (= bb #b"..b.."))"
    lines[#lines+1] = wrong("((_ to_fp 3 3) #b"..c..")")
    lines[#lines+1] = "(check-sat)"
    lines[#lines+1] = "(pop 1)"
  end
  assert(count == 4096, "incomplete tiny oracle")
  specialize(lines)
end

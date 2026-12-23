-- Counterexample queries for the translated return values.
return function(ctx)
local op,mode,query,extra = ctx.op,ctx.mode,ctx.query,ctx.extra
local step_kind = ctx.step_kind
local inputs,widths,spec = ctx.inputs,ctx.widths,ctx.spec
local scaled,optional,roots,exp2 = ctx.scaled,ctx.optional,ctx.roots,ctx.exp2
local app,eq,neg,fp,emit = ctx.app,ctx.eq,ctx.neg,ctx.fp,ctx.emit
local output,bad,rounding = ctx.output,ctx.bad,ctx.rounding
local result,present,passes = ctx.result,ctx.present,ctx.passes
local bound = exp2 and fp(ctx.lower)
local second = op=="tiny" and fp(present)
-- tiny is called only below 2^-27 in magnitude. The hand expression
-- "not negative" for a nonzero positive argument does not hold for NaNs.
local tiny_domain = "(assert (bvult (bvand xb #x7FF0000000000000) #x3E40000000000000))"
local function bits(x)
  assert(#x==16 and x:match("^%x+$"),x)
  return fp("#x"..x)
end
local actual = not ctx.decode and fp(result)
local function refute(claim)
  local mismatch = neg(claim)
  for _,poison in ipairs(bad) do mismatch = app("or",poison,mismatch) end
  return app("assert",mismatch)
end
local function matches(flag,value,expected,want)
  return app("and",eq(flag,assert(expected)),app("=>",flag,eq(value,want)))
end
local function wrong(want, expected, pass, other)
  if exp2 then
    return refute(app("and",matches(present,actual,expected,want),matches(passes,bound,pass,other)))
  elseif roots then
    return refute(app("and",eq(present,expected),app("=>",neg(eq(present,"#x00")),eq(actual,want))))
  elseif second then
    return refute(app("and",eq(actual,want),eq(second,expected)))
  elseif optional then
    return refute(app("and",eq(present,assert(expected)),app("=>",present,eq(actual,want))))
  end
  return refute(eq(actual,want))
end

if scaled and query~="vectors" then
  emit("(assert (distinct m (_ bv0 128)))")
  emit("(assert (bvsge e (bvneg (_ bv2300 64))))")
  emit("(assert (bvsle e (_ bv2200 64)))")
end
if query == "tiny" then
  assert(not optional and not scaled)
  local tiny = dofile(assert(arg[0]:match("^(.*/)")) .. "tiny.lua")
  tiny(output, extra, wrong)
elseif query == "vectors" then
  local count = 0
  for line in io.lines(extra) do
    if not line:match("^#") then
      local m,x,y,z = line:match("^(%a+) (%x+) (%x+) result=(%w+)$")
      local eps,expected,pass,other
      if roots then
        m,x,y = line:match("^(%a+) (%x+) (%x+) fast=false$")
        if m then
          z,expected="0000000000000000","#x00"
        elseif op=="cube" then
          local second_test
          m,x,y,z,second_test = line:match("^(%a+) (%x+) (%x+) fast=true y1=(%x+) second=(%a+)$")
          expected=assert(({["true"]="#x02",["false"]="#x01"})[second_test],line)
        else
          m,x,y,z = line:match("^(%a+) (%x+) (%x+) fast=true biased=(%x+)$")
          expected="#x01"
        end
      elseif second then
        local cosine
        m,x,z,cosine = line:match("^(%a+) (%x+) sine=(%x+) cosine=(%x+)$")
        expected=bits(assert(cosine,line))
        y=nil
      elseif exp2 then
        local left,right
        m,x,y,left,right = line:match("^(%a+) (%x+) (%x+) (.-) passes_c=(.*)$")
        assert(m,line)
        local function term(text,key)
          if text=="false" then return "false","0000000000000000" end
          return "true",assert(text:match("^true "..key.."=(%x+)$"),line)
        end
        local fast = op=="fast"
        expected,z = term(assert(left:match(fast and "^some=(.*)$" or "^passes_pair=(.*)$")),fast and "ub" or "result_pair")
        pass,other = term(right,fast and "c_lb" or "result_c")
        other=bits(other)
      elseif optional then
        local key = op == "test" and "gives" or "some"
        local field = op == "decide" and "result" or "ub"
        m,x,y,eps,z = line:match("^(%a+) (%x+) (%x+) (%x+) "..key.."=true "..field.."=(%x+)$")
        expected = "true"
        if not m then
          m,x,y,eps = line:match("^(%a+) (%x+) (%x+) (%x+) "..key.."=false$")
          expected,z = "false","0000000000000000"
        end
        assert(eps and #eps==16,line)
      end
      if op=="div" then
        m,x,y,z = line:match("^(%a+) (%x+) (%x+) %x+ %x+ result=(%w+) spec=%w+ ieee=%w+$")
        assert(m and #x==16 and #y==16 and (z=="nan" or #z==16),line)
      elseif scaled then
        m,x,y,eps,z = line:match("^(%a+) ([01]) (%x+) (%x+) result=(%x+)$")
        assert(m and #y==32 and #eps==16 and #z==16, line)
      elseif step_kind then
        m,x,y,z = line:match("^(%a+) (%x+) (%x) result=(%w+)$")
        assert(m and #x==(step_kind==32 and 8 or 16) and #y==1 and (z=="nan" or (#z==16 and z:match("^%x+$"))), line)
      else
        assert(m and #x == 16 and (second or #y == 16) and (z == "nan" or (#z == 16 and z:match("^%x+$"))), line)
      end
      if m == mode then
        emit("(push 1)")
        for i,bits in ipairs({x,y,eps}) do emit(app("assert",eq(inputs[i],"#x"..bits))) end
        emit(wrong(z == "nan" and "(_ NaN 11 53)" or bits(z),expected,pass,other))
        emit(ctx.z3 and "(check-sat-using (then simplify solve-eqs simplify smt))" or "(check-sat)")
        emit("(pop 1)")
        count = count+1
      end
    end
  end
  assert(count > 0, "empty vectors")
elseif query=="cell" then
  assert(scaled)
  local hand = assert(io.open(extra)):read("*a")
  -- Use the compiled round_scaled as the implementation of the cell
  -- lemma. Bind its m and e arguments to the cell parameters.
  local model = assert(hand:match("(.-)\n; claim"))
  model = model:gsub("%(set%-logic [^\n]+",""):gsub("%(declare%-const nb [^\n]+","")
  model = model:gsub("define%-fun ([me]) %(%)","define-fun cell_%1 ()")
  emit(model)
  emit("(assert (= m cell_m))")
  emit("(assert (= e cell_e))")
  emit("(assert (bvuge q (bvshl (_ bv1 128) (_ bv73 128))))")
  emit("(assert (bvult q (bvshl (_ bv1 128) (_ bv127 128))))")
  emit(wrong("(rcell negative q r E)"))
  emit("(check-sat)")
elseif query == "equivalence" or query=="special" or query=="range" or query=="chain" or ctx.decode then
  local hand = assert(io.open(extra)):read("*a")
  local model = assert(hand:match("(.-)\n; claim"))
  model = model:gsub("%(set%-logic [^\n]+", "")
  for _,v in ipairs(inputs) do
    local n
    model,n = model:gsub("%(declare%-const "..v.." %(_ BitVec "..(widths[v] or 64).."%)%)","")
    assert(n==1,"missing input "..v)
  end
  if (scaled or op=="div") and (query=="equivalence" or query=="range") then
    -- Bitwuzla rejects the 129-bit specification even when the parser
    -- never needs it for a comparison of two implementations. Omit only
    -- these closed definitions. Keep every assertion and fail on any use.
    local unused = {rscaled=true,rcell=true,spec=true}
    model = model:gsub(";[^\n]*",""):gsub("%b()",function(term)
      if unused[term:match("^%(define%-fun (%S+) ")] then return "" end
    end)
    for symbol in model:gmatch("[^%s()]+") do
      assert(not unused[symbol],"omitted definition is referenced: "..symbol)
    end
  end
  emit(model)
  if op=="div" and query~="special" then emit("(assert (=> (not special) divided))") end
  if ctx.decode then
    local conditions = {}
    for _,v in ipairs(inputs) do
      local fields = result[v]
      if query=="equivalence" then
        for _,field in ipairs({"m","q","negative"}) do
          conditions[#conditions+1] = eq(fields[field],app(field.."_of",v))
        end
      else
        assert(query=="property")
        local x = fp(v)
        emit(app("assert",neg(app("or",app("fp.isNaN",x),app("fp.isInfinite",x)))))
      end
    end
    if query=="property" then
      local function wide(v) return app("(_ to_fp 15 113)","RNE",fp(v)) end
      if result.xb then
        emit(refute(eq(result.xb.wide,wide("xb"))))
      else
        emit(refute(eq(app("fp.mul","RNE",result.ab.wide,result.bb.wide),
                       app("fp.mul","RNE",wide("ab"),wide("bb")))))
      end
    else
      emit(refute(app("and",unpack(conditions))))
    end
  elseif query=="special" then
    emit("(assert special)")
    emit(wrong("(divrm a b)"))
  elseif query=="range" then
    local d = ctx.division
    emit("(assert (not special))")
    emit(refute(app("and",assert(d.reach),eq(d.q,"q"),eq(d.m,"m"),eq(d.e,"e"),
                    eq(d.negative,"negative"),"(bvuge q (bvshl (_ bv1 128) (_ bv73 128)))",
                    "(bvult q (bvshl (_ bv1 128) (_ bv127 128)))",
                    "(bvsge e (bvneg (_ bv2300 64)))","(bvsle e (_ bv2200 64))")))
  elseif query=="chain" then
    emit(wrong("spec"))
  elseif roots then
    local tag = op=="cube" and "(ite second #x02 #x01)" or "#x01"
    emit(wrong(op=="cube" and "y1" or "biased", "(ite fast "..tag.." #x00)"))
  elseif second then
    assert(hand:find(tiny_domain,1,true),"tiny domain changed")
    emit(tiny_domain)
    emit(wrong("sine","cosine"))
  elseif exp2 then
    if op=="fast" then emit(wrong("ub","some","passes_c","c_lb"))
    else emit(wrong("result_pair","passes_pair","passes_c","result_c")) end
  elseif step_kind == 64 then
    emit(refute(eq(result, "result_bits")))
  else
    emit(wrong(op=="decide" and "result" or optional and "ub" or "result",op=="test" and "gives" or "some"))
  end
  emit("(check-sat)")
else
  assert(query == "property")
  if op=="far" then
    -- The far branch is entered after normalizing a possibly subnormal
    -- smaller argument. Reuse only the domain and constant from the lemma.
    local hand = assert(io.open(extra)):read("*a")
    local domain = assert(hand:match("(%(define%-fun u %(%).-)%(define%-fun result "))
    emit(domain)
    emit(assert(hand:match("(%(assert %(bvuge ub .-)%(assert %(not")))
    emit(wrong(app("fp.fma",rounding,"c","v","u")))
  elseif second then
    emit(tiny_domain)
    local x = fp("xb")
    local sine = app("ite",app("fp.isZero",x),x,app("fp.fma",rounding,x,bits("bc90000000000000"),x))
    emit(wrong(sine,app("fp.fma",rounding,x,app("fp.neg",x),bits("3ff0000000000000"))))
  elseif roots then
    -- 0 declined, 1 accepted, 2 cbrt's second test requested.
    local valid = app("bvule",present,op=="cube" and "#x02" or "#x01")
    local exact = app("fp.sub",rounding,fp(inputs[1]),fp(inputs[2]))
    emit(refute(app("and",valid,app("=>",eq(present,"#x01"),eq(actual,exact)))))
  elseif exp2 then
    emit(refute(app("=>",present,app("and",passes,eq(actual,bound)))))
  elseif scaled then
    emit(wrong(scaled.specification(rounding)))
  elseif step_kind == 64 then
    emit("(define-fun ir_s () Float64 ((_ to_fp 11 53) sb))")
    emit("(define-fun ir_up ((x Float64) (xb (_ BitVec 64))) (_ BitVec 64) (ite (fp.isZero x) #x0000000000000001 (ite (fp.gt x (_ +zero 11 53)) (bvadd xb #x0000000000000001) (bvsub xb #x0000000000000001))))")
    emit("(define-fun ir_down ((x Float64) (xb (_ BitVec 64))) (_ BitVec 64) (bvxor #x8000000000000000 (ir_up (fp.neg x) (bvxor xb #x8000000000000000))))")
    emit("(define-fun ir_spec () (_ BitVec 64) (ite (= ((_ extract 0 0) cb) #b1) (ir_up ir_s sb) (ite (= ((_ extract 1 1) cb) #b1) (ir_down ir_s sb) sb)))")
    emit(refute(eq(result, "ir_spec")))
  elseif step_kind == 32 then
    emit("(define-fun ir_s () Float32 ((_ to_fp 8 24) sb))")
    emit("(define-fun ir_up ((x Float32) (xb (_ BitVec 32))) (_ BitVec 32) (ite (fp.isZero x) #x00000001 (ite (fp.gt x (_ +zero 8 24)) (bvadd xb #x00000001) (bvsub xb #x00000001))))")
    emit("(define-fun ir_down ((x Float32) (xb (_ BitVec 32))) (_ BitVec 32) (bvxor #x80000000 (ir_up (fp.neg x) (bvxor xb #x80000000))))")
    emit("(define-fun ir_spec () (_ BitVec 32) (ite (= ((_ extract 0 0) cb) #b1) (ir_up ir_s sb) (ite (= ((_ extract 1 1) cb) #b1) (ir_down ir_s sb) sb)))")
    emit(wrong("((_ to_fp 11 53) RNE ((_ to_fp 8 24) ir_spec))"))
  elseif op == "decide" then
    emit("(define-fun ir_up ((x (_ BitVec 64))) (_ BitVec 64) (ite (= (bvand x #x7FFFFFFFFFFFFFFF) #x0000000000000000) #x0000000000000001 (ite (= ((_ extract 63 63) x) #b0) (bvadd x #x0000000000000001) (bvsub x #x0000000000000001))))")
    emit("(define-fun ir_down ((x (_ BitVec 64))) (_ BitVec 64) (bvxor (ir_up (bvxor x #x8000000000000000)) #x8000000000000000))")
    emit("(define-fun ir_F ((x Float64)) (_ FloatingPoint 15 113) ((_ to_fp 15 113) RNE x))")
    local lo,hi
    if mode == "upward" then
      lo,hi = "(ir_down "..result..")", result
    elseif mode == "downward" then
      lo,hi = result, "(ir_up "..result..")"
    else
      local nonneg = "(= ((_ extract 63 63) "..result..") #b0)"
      lo = "(ite "..nonneg.." "..result.." (ir_down "..result.."))"
      hi = "(ite "..nonneg.." (ir_up "..result..") "..result..")"
    end
    emit("(assert (fp.geq "..fp("epsb").." (_ +zero 11 53)))")
    local sum_lo = "(fp.add RTN (ir_F "..fp("fhb")..") (ir_F "..fp("flb").."))"
    local sum_hi = "(fp.add RTP (ir_F "..fp("fhb")..") (ir_F "..fp("flb").."))"
    local below = "(fp.sub RTN (fp.sub RTN "..sum_lo.." (ir_F "..fp(lo)..")) (ir_F "..fp("epsb").."))"
    local above = "(fp.sub RTN (fp.sub RTN (ir_F "..fp(hi)..") "..sum_hi..") (ir_F "..fp("epsb").."))"
    emit(refute(app("=>",present,app("and",app("fp.gt",below,"(_ +zero 15 113)"),app("fp.gt",above,"(_ +zero 15 113)")))))
  elseif optional then
    local function endpoint(inner)
      return app("fp.add",rounding,fp("fhb"),app("fp."..inner,rounding,fp("flb"),fp("epsb")))
    end
    emit(refute(app("=>",present,app("and",eq(actual,endpoint("add")),eq(actual,endpoint("sub"))))))
  else
    emit(wrong(app("fp."..spec,rounding,fp("ab"),fp("bb"))))
  end
  emit("(check-sat)")
end
print(table.concat(output,"\n"))
end

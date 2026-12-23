-- Translate optimized scalar Rust wrappers, with no inlining assumptions about
-- their helpers. Only accept the LLVM subset below. Input must be valid IR
-- from the pinned compiler. The parser does not replace LLVM's verifier.
local file, name, query, extra = ...
local z3 = query=="z3-vectors" or query=="z3-property"
if z3 then query = query:sub(4) end
local function fail(message) error((name or "?") .. ": " .. message, 0) end
local step_kind = name == "step_f64" and 64 or name == "step_f32" and 32
local op, mode
if step_kind then op, mode = name, "any" else op, mode = name:match("^([%a_]+)_(%a+)$") end
local decode = op=="exact_fma" or op=="exact_fma_decoded"
local spec = ({sum="add", product="mul",div="div"})[op]
local optional = op == "pair" or op == "pair_scaled" or op == "pair_scaled_fast" or op == "decide" or op == "test"
local directory = assert(arg[0]:match("^(.*/)"))
local integer = dofile(directory.."integer.lua")
local scaled = op=="scale" and dofile(directory.."scale.lua")
local roots = op=="cube" or op=="root"
local tiny = op=="tiny"
local exp2 = op=="eps" or op=="fast"
local branch_inputs = {far={"ub","vb"}, cube={"yb","db"}, root={"rb","db"},
                       tiny={"xb"}, eps={"fhb","flb"}, fast={"fhb","flb"}}
assert(step_kind or decode or scaled or optional or spec or branch_inputs[op], "unknown wrapper family")
local rounding = (decode or step_kind) or assert(({upward="RTP", downward="RTN", towardzero="RTZ"})[mode])
local function app(f, ...) return "(" .. f .. " " .. table.concat({...}, " ") .. ")" end
local function neg(x) return app("not", x) end
local function fp(x) return app("(_ to_fp 11 53)", x) end
local function fp32(x) return app("(_ to_fp 8 24)", x) end
local function ite(c, a, b) return app("ite", c, a, b) end
local function eq(x, y) return app("=", x, y) end

-- Use bit vectors for both double and i64. Arithmetic NaNs have arbitrary
-- payload and sign. Bit casts, fabs and fneg preserve the other bits.
local sort = {float="(_ BitVec 32)", i32="(_ BitVec 32)",i4="(_ BitVec 4)", i8="(_ BitVec 8)", i128="(_ BitVec 128)", i1="Bool", double="(_ BitVec 64)", i64="(_ BitVec 64)"}
local output, serial, bad = {}, 0, {}
local function emit(line) output[#output+1] = line end
local function fresh()
  serial = serial + 1
  return "ir" .. serial
end
local function define(t, expr)
  local v = fresh()
  emit(app("define-fun", v, "()", assert(sort[t]), expr))
  return v
end
local function arithmetic(f, ...)
  local v = fresh()
  emit(app("declare-const", v, sort.double))
  local operation = app("fp." .. f, "RNE", ...)
  if z3 then
    -- Z3 can constant-fold the inverse conversion on non-NaN paths. Its
    -- value on a NaN is unspecified, so take arbitrary NaN bits there.
    emit(app("assert",app("fp.isNaN",fp(v))))
    v = define("double",ite(app("fp.isNaN",operation),v,app("fp.to_ieee_bv",operation)))
  else
    emit(app("assert", eq(fp(v),operation)))
  end
  return "double", v
end

local args = {["%x"]="ab", ["%y"]="bb"}
local types = {["%x"]="double", ["%y"]="double"}
if optional then
  args["%x"],args["%y"],args["%z"] = "fhb","flb","epsb"
  types["%z"] = "double"
end
if scaled then
  args = {["%negative"]="(= ((_ extract 0 0) nb) #b1)", ["%m"]="m", ["%e"]="e"}
  types = {["%negative"]="i1", ["%m"]="i128", ["%e"]="i64"}
elseif step_kind then
  args = {["%s"]="sb", ["%c"]="((_ zero_extend 4) cb)"}
  types = {["%s"]=step_kind == 32 and "float" or "double", ["%c"]="i8"}
end
local special = {
  ["1.000000e+00"]="#x3ff0000000000000",
  ["2.000000e+00"]="#x4000000000000000", ["2.500000e-01"]="#x3fd0000000000000",
  ["2.441000e-04"]="#x3f2ffea308ae246b",
  ["0.000000e+00"]="#x0000000000000000", ["-0.000000e+00"]="#x8000000000000000",
  ["+inf"]="#x7ff0000000000000", ["-inf"]="#xfff0000000000000"
}
local nondeterministic = {}
local function value(t, s)
  if args[s] then
    assert(types[s] == t, "type mismatch " .. s)
    if nondeterministic[s] then
      assert(nondeterministic[s] == 1, "multiple uses of undef phi")
      nondeterministic[s] = 2
    end
    return args[s]
  end
  if t == "double" then
    if special[s] then return special[s] end
    local hex = s:match("^f0x(%x+)$")
    if hex and #hex == 16 then return "#x" .. hex end
  elseif t == "float" then
    if s == "0.000000e+00" then return "#x00000000" end
    if s == "-0.000000e+00" then return "#x80000000" end
  elseif (t == "i64" or t=="i128" or t=="i8" or t=="i32") and s:match("^%-?%d+$") then
    -- Keep the numerals as strings. Many are not representable by Lua numbers.
    local bv = "(_ bv" .. s:gsub("^%-", "") .. " " .. t:sub(2) .. ")"
    return s:sub(1,1) == "-" and app("bvneg", bv) or bv
  elseif t == "i1" and (s == "true" or s == "false") then
    return s
  end
  fail("unknown operand " .. tostring(s) .. " of type " .. t)
end

local function compare(pred, a, b)
  local order, rel = pred:match("^([ou])(%a+)$")
  local cmp = ({eq="eq", ne="eq", lt="lt", le="leq", gt="gt", ge="geq"})[rel]
  if not cmp then fail("unsupported fcmp " .. pred) end
  local nan = app("or", app("fp.isNaN", a), app("fp.isNaN", b))
  local test = app("fp." .. cmp, a, b)
  if rel == "ne" then test = neg(test) end
  if order == "u" then return app("or", nan, test) end
  return app("and", neg(nan), test)
end

local function instruction(s, poison)
  local function sign(word) return app("(_ extract 63 63)",word) end
  local fpclass = s:match("^tail call i1 @llvm%.is%.fpclass%.f64%(double (%S+), /%* %(nan inf zero%) %*/ i32 615%)$")
  if fpclass then
    local x = fp(value("double",fpclass))
    return "i1",app("or",app("fp.isNaN",x),app("fp.isInfinite",x),app("fp.isZero",x))
  end
  local int_type,int_value = integer(s,poison,value,app,neg,eq,ite)
  if int_type then return int_type,int_value end
  local t,a,b,c = s:match("^(f%a+) double (%S+), (%S+)$")
  local f = ({fadd="add", fsub="sub", fmul="mul", fdiv="div"})[t]
  if f then return arithmetic(f, fp(value("double",a)), fp(value("double",b))) end
  a,b = s:match("^fmul nnan double (%S+), (%S+)$")
  if a then
    local x,y = fp(value("double",a)),fp(value("double",b))
    local kind, result = arithmetic("mul",x,y)
    poison(app("or",app("fp.isNaN",x),app("fp.isNaN",y),app("fp.isNaN",fp(result))))
    return kind,result
  end
  a,b,c = s:match("^tail call double @llvm%.fma%.f64%(double (%S+), double (%S+), double (%S+)%)$")
  if a then return arithmetic("fma", fp(value("double",a)), fp(value("double",b)), fp(value("double",c))) end
  a,b = s:match("^tail call double @llvm%.copysign%.f64%(double (%S+), double (%S+)%)$")
  if a then
    return "double",app("bvor",app("bvand",value("double",a),"#x7fffffffffffffff"),
                        app("bvand",value("double",b),"#x8000000000000000"))
  end
  a = s:match("^tail call double @llvm%.fabs%.f64%(double (%S+)%)$")
  if a then return "double", app("bvand", value("double",a), "#x7fffffffffffffff") end
  a = s:match("^fneg double (%S+)$")
  if a then return "double", app("bvxor", value("double",a), "#x8000000000000000") end
  a = s:match("^fpext float (%S+) to double$")
  if a then
    local v = fresh()
    emit(app("declare-const", v, sort.double))
    local operation = app("(_ to_fp 11 53)", "RNE", fp32(value("float", a)))
    if z3 then
      emit(app("assert", app("fp.isNaN", fp(v))))
      v = define("double", ite(app("fp.isNaN", operation), v, app("fp.to_ieee_bv", operation)))
    else
      emit(app("assert", eq(fp(v), operation)))
    end
    return "double", v
  end
  t,a,b = s:match("^bitcast (%w+) (%S+) to (%w+)$")
  if t and sort[t] and sort[t] == sort[b] then return b, value(t,a) end
  t,a,b = s:match("^fcmp (%a+) double (%S+), (%S+)$")
  if t then return "i1", compare(t, fp(value("double",a)), fp(value("double",b))) end
  t,a,b = s:match("^fcmp (%a+) float (%S+), (%S+)$")
  if t then return "i1", compare(t, fp32(value("float",a)), fp32(value("float",b))) end
  local it
  t,a,b = s:match("^icmp samesign (%a+) i64 (%S+), (%S+)$")
  if t then
    it = "i64"
    poison(neg(eq(sign(value("i64",a)),sign(value("i64",b)))))
  else
    t,it,a,b = s:match("^icmp (%a+) (i%d+) (%S+), (%S+)$")
    if it ~= "i64" and it ~= "i32" and it ~= "i8" then t = nil end
  end
  if t then
    a,b = value(it,a), value(it,b)
    if t == "eq" then return "i1", eq(a,b) end
    if t == "ne" then return "i1", neg(eq(a,b)) end
    if t:match("^[su][gl][te]$") then return "i1", app("bv"..t,a,b) end
  end
  local other
  c,t,a,other,b = s:match("^select i1 (%S+), (%w+) (%S+), (%w+) (%S+)$")
  if c and t == other then return t, ite(value("i1",c), value(t,a), value(t,b)) end
  local code
  code,t,a,b = s:match("^([%a ]+) (i%d+) (%S+), (%S+)$")
  if code then
    a,b = value(t,a),value(t,b)
    if code == "and" or code == "or" or code == "xor" then
      return t, app(t == "i1" and code or "bv"..code, a,b)
    end
    if t == "i64" then
      if code == "add nuw" then
        -- A reachable overflow is itself a counterexample. Never assume nuw.
        poison(app("bvult", app("bvadd",a,b), a))
        return t, app("bvadd",a,b)
      end
      if code == "ashr" or code == "lshr" or code == "shl" then
        poison(app("bvuge",b,"(_ bv64 64)"))
        return t, app("bv"..code,a,b)
      end
    end
    if (t == "i64" or t == "i32") and (code == "add" or code == "sub" or code == "mul") then
      return t, app("bv"..code,a,b)
    end
  end
  fail("unsupported instruction " .. s)
end

-- Build a DAG first. A phi input is selected by its incoming edge, not
-- simply by whether the predecessor block ran.
emit("(set-logic QF_BVFP)")
local inputs = step_kind and {"sb","cb"} or op=="exact_fma" and {"xb"} or branch_inputs[op] or scaled and {"nb","m","e"} or optional and {"fhb","flb","epsb"} or {"ab","bb"}
if branch_inputs[op] then args["%x"],args["%y"]=unpack(inputs) end
local widths = {nb=4,cb=4,sb=step_kind or 64,m=128,e=64}
for _,v in ipairs(inputs) do emit(app("declare-const",v,sort["i"..(widths[v] or 64)])) end
local symbol = "@_RNv%w+_12core_math_rs" .. #name .. name
local scale_signature
if scaled then symbol,scale_signature = scaled.target(file,symbol) end
local division = {}
local function compile(symbol, signature_override, initial, tuple, depth, scalar)
  scalar = scalar or "double"
  assert(depth <= 2, "unsupported call depth")
  local tag = tuple=="bounds" and "i64" or "i1"
  local tail = tiny and "double" or "i8"
  local aggregate = (optional or exp2) and "{ "..tag..", double }" or tuple and "{ double, "..tail.." }"
  local blocks, current, entry = {}
  local function parse(line)
    line = line:gsub(";.*$", ""):match("^%s*(.-)%s*$")
    if line == "" then return end
    line = line:gsub(", !prof !%d+$","")
    if line:match("^tail call void @_RN%w+_4core9panicking11panic_const23panic_const_div_by_zero%(") then
      assert(not current.term)
      current.panic = true
      return
    end
    local label = line:match("^([%w_.$]+):$")
    if label then
      assert(not blocks[label], "duplicate block")
      current = {label=label, body={}, incoming={}, successors={}}
      blocks[label] = current
      entry = entry or current
      return
    end
    assert(current and not current.term, "instruction outside block")
    local dst, expr = line:match("^(%%%S+) = (.+)$")
    if dst then
      current.body[#current.body+1] = {dst,expr}
      return
    end
    current.term = line
    local condition, yes, no = line:match("^br i1 (%S+), label %%%s*(%S+), label %%%s*(%S+)$")
    local target = line:match("^br label %%%s*(%S+)$")
    if condition then
      current.condition = condition
      current.successors = {yes,no}
    elseif target then
      current.successors = {target}
    else
      if line=="unreachable" and current.panic then return end
      current.result = line:match("^ret "..(aggregate or scalar).." (%S+)$")
      if not current.result then fail("unsupported terminator " .. line) end
    end
  end

  local found, active = false, false
  for line in io.lines(file) do
    -- LLVM merges the identical downward and toward-zero implementations
    -- of round_pair. Only follow a direct alias with the same signature.
    local alias = line:match("^"..symbol.." = unnamed_addr alias { i1, double } %(double, double, double%), ptr (@_RNv%w+_12core_math_rs[%w_]+)$")
    if (optional or exp2) and alias then symbol = alias end
    if op=="far" then
      symbol = line:match("^"..symbol.." = unnamed_addr alias double %(double, double%), ptr (@_RNv%w+_12core_math_rs[%w_]+)$") or symbol
    end
    if line:match("^define .*"..symbol.."%(") then
      assert(not found, "duplicate wrapper")
      local signature = signature_override
        or step_kind == 64 and "noundef double @%S+%(double noundef %%s, i8 noundef %%c%)"
        or step_kind == 32 and "noundef double @%S+%(float noundef %%s, i8 noundef %%c%)"
        or tiny and "{ double, double } @%S+%(double noundef %%x%)"
        or roots and "{ double, i8 } @%S+%(double noundef %%x, double noundef %%y%)"
        or op=="far" and mode~="upward" and "noundef double @%S+%(double noundef returned %%x, double noundef %%y%)"
        or (optional or exp2) and "{ i1, double } @%S+%(double noundef %%x, double noundef %%y, double noundef %%z%)"
        or "noundef double @%S+%(double noundef %%x, double noundef %%y%)"
      assert(line:match("^define "..signature.." unnamed_addr #%d+ !guid !%d+ {$"), line)
      found, active = true, true
    elseif active then
      if line == "}" then active = false else parse(line) end
    end
  end
  assert(found and not active and entry, "missing or incomplete wrapper " .. name)
  local order = {}
  local function visit(block)
    assert(block and block.term, "missing block or terminator")
    assert(not block.visiting, "loop")
    if block.done then return end
    block.visiting = true
    for _,child in ipairs(block.successors) do visit(blocks[child]) end
    block.visiting, block.done = false, true
    order[#order+1] = block
  end
  visit(entry)
  for _,block in pairs(blocks) do assert(block.done, "disconnected block") end

  local deferred = {}
  local function observe(reach, condition)
    if condition then bad[#bad+1] = app("and",reach,condition) end
  end
  local function phi(t, list, incoming, dst, propagate)
    local seen, result = {}, nil
    while true do
      local operand,from,rest = list:match("^%[ (%S+), %%%s*(%S+) %](.*)$")
      assert(operand and incoming[from] and not seen[from], "bad phi " .. list)
      seen[from] = true
      local v
      if operand == "undef" and t == "double" and (optional or roots or exp2) then
        -- Rust's absent payload. Give this edge arbitrary bits and only
        -- accept a single use of the phi, in a select below.
        v = fresh()
        emit(app("declare-const",v,sort.double))
        nondeterministic[dst] = 1
      else
        propagate(operand,incoming[from])
        v = value(t,operand)
      end
      result = result and ite(incoming[from],v,result) or v
      if rest == "" then break end
      list = assert(rest:match("^, (.+)$"))
    end
    for from in pairs(incoming) do assert(seen[from], "missing phi edge") end
    return result
  end

  local result, present
  local partial, pairs_by_name = {}, {}
  for i = #order,1,-1 do
    local block = order[i]
    local reach = block == entry and initial or assert(block.reach)
    if block.panic then bad[#bad+1] = reach end
    for _,item in ipairs(block.body) do
      local dst, expr = unpack(item)
      assert(not args[dst], "duplicate SSA definition")
      local t, list = expr:match("^phi (%w+) (.+)$")
      -- Poison propagates through ordinary SSA operations. A select observes
      -- its condition and only the chosen arm. A phi observes one edge.
      local function poison(condition)
        local prior = deferred[dst]
        deferred[dst] = define("i1",prior and app("or",prior,condition) or condition)
      end
      local function propagate(src,when)
        local p = deferred[src]
        if p then poison(when and app("and",when,p) or p) end
      end
      local cond,yes,no = expr:match("^select i1 (%S+), %w+ (%S+), %w+ (%S+)$")
      local freeze = expr:match("^freeze i128 (%S+)$")
      if cond then
        propagate(cond)
        local choice = value("i1",cond)
        propagate(yes,choice)
        propagate(no,neg(choice))
      elseif not t and not freeze then
        for src in expr:gmatch("%%[%w_.$]+") do propagate(src) end
      end
      local divisor = expr:match("^udiv i128 %S+, (%S+)$")
      if divisor then
        observe(reach,deferred[divisor])
        observe(reach,eq(value("i128",divisor),"(_ bv0 128)"))
      end
      local v
      local flag = expr:match("^insertvalue { "..tag..", double } poison, "..tag.." (%S+), 0$")
      local prev, payload = expr:match("^insertvalue { "..tag..", double } (%S+), double (%S+), 1$")
      local first = expr:match("^insertvalue { double, "..tail.." } poison, double (%S+), 0$")
      local pair,flags = expr:match("^insertvalue { double, "..tail.." } (%S+), "..tail.." (%S+), 1$")
      local f,x,y = expr:match("^tail call noundef double (@_R[%w_]+)%(double noundef (%S+), double noundef (%S+)%)$")
      local g,n,m,e = expr:match("^tail call fastcc { double, i8 } (@_R[%w_]+)%(i1 noundef zeroext (%S+), i128 noundef (%S+), i64 noundef (%S+)%)$")
      local extract = expr:match("^extractvalue { double, i8 } (%S+), 0$")
      if op=="div" and (f or g) then
        observe(reach,deferred[dst])
        local old,oldtypes = args,types
        local sig
        if f then
          sig = "noundef double "..f.."%(double noundef %%a, double noundef %%b%)"
          args = {["%a"]=value("double",x),["%b"]=value("double",y)}
          types = {["%a"]="double",["%b"]="double"}
        else
          sig = "internal fastcc { double, i8 } "..g.."%(i1 noundef zeroext %%negative, i128 noundef %%m, i64 noundef %%e%)"
          args = {["%negative"]=value("i1",n),["%m"]=value("i128",m),["%e"]=value("i64",e)}
          types = {["%negative"]="i1",["%m"]="i128",["%e"]="i64"}
        end
        if g then
          assert(not division.reach,"multiple scaling calls")
          division.reach,division.negative,division.m,division.e = reach,args["%negative"],args["%m"],args["%e"]
        end
        local v,flags = compile(f or g,sig,reach,g~=nil,depth+1)
        args,types = old,oldtypes
        if g then pairs_by_name[dst] = {assert(flags),v}
        else types[dst],args[dst] = "double",v end
      elseif op=="div" and extract then
        types[dst],args[dst] = "double",assert(pairs_by_name[extract])[2]
      elseif tuple and first then
        partial[dst] = value("double",first)
      elseif tuple and pair then
        pairs_by_name[dst] = {value(tail,flags),assert(partial[pair])}
      elseif (optional or exp2) and flag then
        partial[dst] = value(tag,flag)
      elseif (optional or exp2) and prev then
        pairs_by_name[dst] = {assert(partial[prev]),value("double",payload)}
      else
        if t then v = phi(t,list,block.incoming,dst,propagate) else t,v = instruction(expr,poison) end
        if op=="div" and mode=="towardzero" and depth==1 and dst=="%_20" then
          -- Only this mode inlines round_scaled. Identify the same argument
          -- values at the final exponent subtraction. The range query checks
          -- each projection against the quotient/remainder specification.
          assert(expr=="sub nsw i64 %.neg5, %5")
          division.reach,division.e = reach,v
          division.m,division.negative = value("i128","%m"),value("i1","%negative")
        end
        if op=="div" and divisor then
          assert(not division.q,"multiple unsigned divisions")
          division.q = v
        end
        if freeze and deferred[freeze] then
          local arbitrary = fresh()
          emit(app("declare-const",arbitrary,sort.i128))
          v = ite(deferred[freeze],arbitrary,v)
        end
        types[dst], args[dst] = t, define(t,v)
      end
    end
    observe(reach,deferred[block.result or block.condition])
    if block.result then
      if aggregate then
        assert(not present, "multiple tuple returns")
        present,result = unpack(assert(pairs_by_name[block.result]))
      else
        local v = value(scalar, block.result)
        result = result and ite(reach,v,result) or v
      end
    else
      for n,label in ipairs(block.successors) do
        local child, edge = blocks[label], reach
        if block.condition then
          local c = value("i1",block.condition)
          edge = define("i1",app("and",reach,n == 1 and c or neg(c)))
        end
        assert(not child.incoming[block.label], "duplicate edge")
        child.incoming[block.label] = edge
        child.reach = child.reach and define("i1",app("or",child.reach,edge)) or edge
      end
    end
  end
  return assert(result),present
end

local result,present,lower,passes
if decode then
  local project = dofile(directory.."decode.lua")
  result = {}
  for _,input in ipairs(inputs) do
    result[input] = project(compile,function(x)
      args,types = {["%x"]=x},{["%x"]="double"}
    end,function(p) bad[#bad+1]=p end,app,input)
  end
elseif exp2 then
  -- Translate both calls from the same IR. The two constants are checked
  -- against src/exp2/mod.rs before running the translator.
  local function bounds(eps)
    local ty = ({upward="6Upward",downward="8Downward",towardzero="10TowardZero"})[mode]
    local fn = "@_RINvNtNt%w+_12core_math_rs8rounding6biased6c_testNtB4_"..ty.."EB6_"
    local sig = "{ i64, double } "..fn.."%(double noundef %%fh, double noundef %%fl, double noundef %%eps%)"
    args = {["%fh"]="fhb",["%fl"]="flb",["%eps"]=eps}
    types = {["%fh"]="double",["%fl"]="double",["%eps"]="double"}
    local v,tag = compile(fn,sig,"true","bounds",0)
    bad[#bad+1] = app("bvugt",tag,"(_ bv1 64)")
    return v,eq(tag,"(_ bv1 64)")
  end
  if op=="eps" then
    result,present = bounds("#x3c10000000000000")
  else
    local pair = "pair_"..mode
    args["%z"],types["%z"] = "#x3c10000000000000","double"
    result,present = compile("@_RNv%w+_12core_math_rs"..#pair..pair,nil,"true","option",0)
  end
  lower,passes = bounds("#x3c0fd00000000000")
else
  result,present = compile(symbol,scale_signature,"true",scaled or roots or tiny,0)
end
dofile(directory.."queries.lua")({
  op=op, mode=mode, step_kind=step_kind, z3=z3, decode=decode, division=division, query=query, extra=extra, inputs=inputs, widths=widths, spec=spec,
  scaled=scaled, optional=optional, roots=roots, exp2=exp2, rounding=rounding,
  app=app, eq=eq, neg=neg, fp=fp, emit=emit, output=output, bad=bad,
  result=result, present=present, lower=lower, passes=passes,
})

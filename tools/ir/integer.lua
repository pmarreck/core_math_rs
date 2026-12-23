-- Extra integer instructions used by round_scaled and the division helpers.
-- An overstrong LLVM promise must become a failing proof obligation.
local function bv(n,w) return "(_ bv" .. n .. " " .. w .. ")" end
local function extend(kind, n, x) return "((_ " .. kind .. "_extend " .. n .. ") " .. x .. ")" end
local function low(n, x) return "((_ extract " .. (n-1) .. " 0) " .. x .. ")" end
return function(s, poison, value, app, neg, eq, ite)
  local t,v = s:match("^tail call range%(i(%d+) 0, %d+%) i%d+ @llvm%.ctlz%.i%d+%(i%d+ (%S+), i1 false%)$")
  if t then
    local n = tonumber(t)
    local ty = "i"..t
    assert(s == "tail call range("..ty.." 0, "..(n+1)..") "..ty.." @llvm.ctlz."..ty.."("..ty.." "..v..", i1 false)")
    local x = value(ty,v)
    local count = bv(n,n)
    for i=0,n-1 do
      count = ite(eq("((_ extract "..i.." "..i..") "..x..")","#b1"),bv(n-1-i,n),count)
    end
    return ty,count
  end
  local a,b = s:match("^tail call i64 @llvm%.smax%.i64%(i64 (%S+), i64 (%S+)%)$")
  if a then
    a,b = value("i64",a),value("i64",b)
    return "i64",ite(app("bvsgt",a,b),a,b)
  end
  local flags,w,x,r = s:match("^trunc ([%a ]*)i(%d+) (%S+) to i(%d+)$")
  if flags then
    local n,m = tonumber(w),tonumber(r)
    assert(n>m and (flags=="" or flags=="nuw " or flags=="nuw nsw "))
    x = value("i"..w,x)
    local y = low(m,x)
    if flags:find("nuw") then poison(neg(eq(x,extend("zero",n-m,y)))) end
    if flags:find("nsw") then poison(neg(eq(x,extend("sign",n-m,y)))) end
    return "i"..r,m==1 and eq(y,"#b1") or y
  end
  flags,w,x,r = s:match("^zext ([%a ]*)i(%d+) (%S+) to i(%d+)$")
  if flags then
    local n,m = tonumber(w),tonumber(r)
    assert(n<m and (flags=="" or flags=="nneg "))
    x = value("i"..w,x)
    if n==1 then x = ite(x,"#b1","#b0") end
    if flags=="nneg " then poison(app("bvslt",x,bv(0,n))) end
    return "i"..r,extend("zero",m-n,x)
  end
  w,x,r = s:match("^sext i(%d+) (%S+) to i(%d+)$")
  if w then
    local n,m = tonumber(w),tonumber(r)
    assert(n<m)
    x = value("i"..w,x)
    if n==1 then x = ite(x,"#b1","#b0") end
    return "i"..r,extend("sign",m-n,x)
  end
  a,b = s:match("^icmp ult i32 (%S+), (%S+)$")
  if a then return "i1",app("bvult",value("i32",a),value("i32",b)) end
  local pred
  pred,t,a,b = s:match("^icmp ([a-z]+) (i128) (%S+), (%S+)$")
  if pred=="ne" or pred=="eq" then
    local same = eq(value(t,a),value(t,b))
    return "i1",pred=="ne" and neg(same) or same
  end
  local freeze = s:match("^freeze i128 (%S+)$")
  if freeze then return "i128",value("i128",freeze) end
  local op
  op,t,a,b = s:match("^([%a ]+) (i%d+) (%S+), (%S+)$")
  if not op then return end
  if op=="or disjoint" then
    a,b = value(t,a),value(t,b)
    poison(neg(eq(app("bvand",a,b),bv(0,t:sub(2)))))
    return t,app("bvor",a,b)
  elseif op=="add nsw" or op=="sub nsw" or op=="add nuw nsw" then
    a,b = value(t,a),value(t,b)
    local code = "bv"..op:sub(1,3)
    local result = app(code,a,b)
    local wide = app(code,extend("sign",1,a),extend("sign",1,b))
    poison(neg(eq(extend("sign",1,result),wide)))
    if op=="add nuw nsw" then poison(app("bvult",result,a)) end
    return t,result
  elseif t=="i128" and (op=="udiv" or op=="mul" or op=="sub") then
    a,b = value(t,a),value(t,b)
    return t,app("bv"..op,a,b)
  end
  if op=="shl nsw" or op=="shl nuw" or op=="shl nuw nsw" or
     (t=="i128" and (op=="shl" or op=="lshr")) then
    local n = tonumber(t:sub(2))
    a,b = value(t,a),value(t,b)
    poison(app("bvuge",b,bv(n,n)))
    local result = app("bv"..op:sub(1,op:find(" ") and 3 or -1),a,b)
    if op:find("nsw") then poison(neg(eq(a,app("bvashr",result,b)))) end
    if op:find("nuw") then poison(neg(eq(a,app("bvlshr",result,b)))) end
    return t,result
  end
end

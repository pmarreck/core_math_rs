-- A value() decoder has no rounding mode. Read all its fields from the
-- optimized projections. Assert return range attributes as obligations.
return function(compile, reset, check, app, input)
  local fields = {}
  local function project(field,ty,attr)
    reset(input)
    local name = "decoded_"..field
    local fn = "@_RNvNtNt%w+_12core_math_rs8rounding9exact_fma"..#name..name
    local signature = "noundef "..attr.." "..ty.." "..fn.."%(double noundef %%x%)"
    fields[field] = compile(fn,signature,"true",nil,0,ty)
  end
  project("negative","i1","zeroext")
  project("m","i128","range%(i128 0, 9007199254740992%)")
  project("q","i32","range%(i32 %-1074, 973%)")
  check(app("bvuge",fields.m,"(_ bv9007199254740992 128)"))
  check(app("bvslt",fields.q,"(bvneg (_ bv1074 32))"))
  check(app("bvsge",fields.q,"(_ bv973 32)"))
  local value = app("fp.mul","RNE",app("(_ to_fp_unsigned 15 113)","RNE",fields.m),
                    app("fp","#b0",app("(_ extract 14 0)",app("bvadd",fields.q,"(_ bv16383 32)")),"(_ bv0 112)"))
  fields.wide = app("ite",fields.negative,app("fp.neg",value),value)
  return fields
end

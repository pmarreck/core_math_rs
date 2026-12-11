-- The coefficient tables written inside the functions of cr_atan2.
return {
  tables = {
    { c = "atan2/tint.h", rust = "src/atan2/tint.rs", name = "S", array = "S", kind = "f64", vis = "" },
    { c = "atan2/tint.h", rust = "src/atan2/tint.rs", name = "T", array = "T", kind = "f64" },
    { c = "atan2/atan2.c", rust = "src/atan2/mod.rs", name = "FINF", array = "finf", kind = "f64", vis = "" },
    { c = "atan2/atan2.c", rust = "src/atan2/mod.rs", name = "ASGN", array = "asgn", kind = "f64", vis = "" },
    { c = "atan2/atan2.c", rust = "src/atan2/mod.rs", name = "B", array = "b", kind = "f64", vis = "" },
    { c = "atan2/atan2.c", rust = "src/atan2/mod.rs", name = "B2", array = "b2", kind = "f64", vis = "" },
  },
}

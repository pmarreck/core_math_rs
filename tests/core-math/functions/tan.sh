# The controls of tan, sourced by check.sh (see tests/core-math/lib.sh for `control` and
# `unit_control`): each makes tan wrong in one way and requires the tests to fail.
controls_tan() {
    control tan-table-ulp tan_matches_core_math src/tan/tables_sc_2.rs 'b(0x3fcdf5164301377a)' 'b(0x3fcdf5164301377b)'
    control tan-sin-table-ulp tan_matches_core_math src/tan/tables_s.rs 'd(0x8402702f5b30f2a9, 0xcb07b25a7b0372a7, -1, 0)' 'd(0x8402702f5b30f2aa, 0xcb07b25a7b0372a7, -1, 0)'
    control tan-cos-table-ulp tan_matches_core_math src/tan/tables_c.rs 'd(0xf7241712d4edde49, 0xf99107e50d631330, 0, 0)' 'd(0xf7241712d4edde4a, 0xf99107e50d631330, 0, 0)'
    control tan-reduction-table-ulp tan_matches_core_math src/tan/tables.rs '0x6dc91b8e909374b8' '0x6dc91b8e909374b9'
    control tan-inverse-table-ulp tan_matches_core_math src/tan/dint_tables.rs '0xfd08e5500fd08e56' '0xed08e5500fd08e56'
    control tan-psfast-ulp tan_matches_core_math src/tan/tables.rs 'b(0x401921fb54442d18)' 'b(0x401921fb54442d19)'
    control tan-pcfast-ulp tan_matches_core_math src/tan/tables.rs 'b(0x3ff0000000000000)' 'b(0x3ff0000000000001)'
    control tan-accurate-ps-ulp tan_matches_core_math src/tan/tables.rs 'd(0xc90fdaa22168c234, 0xc4c6628b80dc1cd1, 3, 0)' 'd(0xc90fdaa22168c235, 0xc4c6628b80dc1cd1, 3, 0)'
    control tan-accurate-pc-ulp tan_matches_core_math src/tan/tables.rs 'd(0x9de9e64df22ef2d2, 0x56e26cd9808c1949, 5, 1)' 'd(0x9de9e64df22ef2d3, 0x56e26cd9808c1949, 5, 1)'
    control tan-exception-ulp tan_matches_core_math src/tan/accurate.rs 'b(0x3e9e000000000151), // 0x1.e000000000151p-22' 'b(0x3e9e000000000152), // 0x1.e000000000151p-22'
    control tan-split-fma tan_matches_core_math src/tan/mod.rs '(hi, fma(a, b, -hi))' '(hi, a * b - hi)'
    control tan-split-fma-div tan_matches_core_math src/tan/mod.rs 'let eh = fma(ah, -h, bh);' 'let eh = ah * -h + bh;'
    # A unit test of the table of exceptions, which the fast path reaches only on their few arguments.
    unit_control tan-exception-unit-ulp tan::accurate::tests::exceptions_are_rounded_correctly src/tan/accurate.rs 'b(0x3eae000000000546), // 0x1.e000000000546p-21' 'b(0x3eae000000000547), // 0x1.e000000000546p-21'
}

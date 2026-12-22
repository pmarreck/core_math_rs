{ pkgs, tools, cargoSetup, librarySource, proofs }:
pkgs.runCommand "core-math-ir-check" {
  nativeBuildInputs = tools ++ [ pkgs.luajit pkgs.bitwuzla pkgs.cvc5 pkgs.z3 ];
} ''
  ${cargoSetup}
  nice -n 19 ${pkgs.util-linux}/bin/ionice -c 3 bash ${./check.sh} ${librarySource} ${proofs} ${./.}
''

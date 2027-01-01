{
  description = "Rust port of CORE-MATH binary64 functions";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/2786a2a72088ecf32aea5b3ec52099e6a7cff78f";
    rust-overlay = {
      url = "github:oxalica/rust-overlay/ea2084066e0f3fed86a76a2654658ed2eb998046";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, rust-overlay }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; overlays = [ rust-overlay.overlays.default ]; };
      rust = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
      vendor = pkgs.rustPlatform.importCargoLock { lockFile = ./Cargo.lock; };
      coreMathSource = pkgs.fetchgit {
        name = "source";
        url = "https://gitlab.inria.fr/core-math/core-math.git";
        rev = "441f0ee772d5643ff21b223ebdaf320505302694";
        hash = "sha256-/4lM3QZNOEW6h0Ndao/5uchzjUSJg99mUc0X/y/JfR4=";
      };
      # The library's own files: a change to the documentation or the plan
      # rebuilds neither the library nor its check.
      librarySource = pkgs.lib.fileset.toSource {
        root = ./.;
        fileset = pkgs.lib.fileset.unions [ ./Cargo.toml ./Cargo.lock ./src ./LICENSE ./NOTICE ];
      };
      # What the oracle check reads. Of tests/proofs, only the vectors, which
      # src/proof_vectors.rs includes: the lemmas and their scripts are
      # checks.proofs' and checks.anchors', so that a proof edit does not rerun
      # the oracle. Of examples, only perf16.rs: Cargo.toml names it (an
      # [[example]] with required-features), and `cargo fmt --check` fails on a
      # target Cargo.toml names whose file is missing. The other examples are
      # found by Cargo itself, so leaving them out leaves them unnamed.
      qualificationSource = pkgs.lib.fileset.toSource {
        root = ./.;
        fileset = pkgs.lib.fileset.unions [
          ./Cargo.toml ./Cargo.lock ./src ./LICENSE ./NOTICE ./examples/perf16.rs
          (pkgs.lib.fileset.difference ./tests ./tests/proofs) ./tests/proofs/vectors
        ];
      };
      # What the anchors check reads: the crate's sources and the lemmas.
      anchorsSource = pkgs.lib.fileset.toSource {
        root = ./.;
        fileset = pkgs.lib.fileset.unions [
          ./src ./tests/proofs/anchors.sh ./tests/proofs/chain.lua ./tests/proofs/smtlib.lua
          (pkgs.lib.fileset.fileFilter (file: file.hasExt "smt2") ./tests/proofs)
        ];
      };
      # What the table check reads: the crate's sources and the generator.
      tablesSource = pkgs.lib.fileset.toSource {
        root = ./.;
        fileset = pkgs.lib.fileset.unions [ ./src ./tools ];
      };
      # The proof check of tests/proofs in steps, each built from the files it
      # reads only, so that a proof edit reruns only the steps it touches: one
      # per lemma (lemma.sh), per control (control.sh, listed in controls.nix)
      # and per vector family (vectors.sh, vectors/FAMILY.txt and the family's
      # lemmas). checks.proofs joins their outputs.
      proofFiles = builtins.readDir ./tests/proofs;
      proofFile = file:
        if proofFiles ? ${file} then builtins.path { path = ./tests/proofs + "/${file}"; name = file; }
        else throw "tests/proofs: no file ${file}";
      # Content-addressed derivations (owner, 2026-12-11). The query of a lemma
      # is a floating content-addressed output, so that an edit to the lemma's
      # comments alone (an anchor moved with the code, a reworded header) gives
      # the same query, and the steps that solve it are reused instead of
      # rerun (early cutoff). Every evaluator needs the experimental feature
      # ca-derivations (./test passes it); with false every derivation is
      # input-addressed, and the attributes are left out entirely, since even
      # __contentAddressed = false needs the feature.
      contentAddressed = true;
      ca = attrs: if contentAddressed then attrs // {
        __contentAddressed = true;
        outputHashMode = "recursive";
        outputHashAlgo = "sha256";
      } else attrs;
      # The query of a lemma: its text without the comment lines no script
      # reads. lemma.sh, chain.lua, form.lua and vectors.sh read the lines
      # "; claim" (as a mark: what follows it on the line is dropped),
      # "; piece", "; by", "; opaque" and "; solvers:"; anchors.sh reads the
      # anchors from the lemmas themselves (checks.anchors), and the controls
      # alter the lemmas themselves.
      proofQuery = file: pkgs.runCommand "core_math_rs-query-${file}" (ca { }) ''
        sed -e '/^;/{/^; \(claim\|piece \|by \|opaque \|solvers: \)/!d;}' -e 's/^; claim.*/; claim/' \
          ${proofFile file} > "$out"
      '';
      lemmaNames = map (pkgs.lib.removeSuffix ".smt2")
        (builtins.filter (file: pkgs.lib.hasSuffix ".smt2" file && proofFiles.${file} == "regular")
          (builtins.attrNames proofFiles));
      proofControls = import ./tests/proofs/controls.nix;
      vectorFiles = builtins.readDir ./tests/proofs/vectors;
      vectorFamilies = map (pkgs.lib.removeSuffix ".txt")
        (builtins.filter (file: pkgs.lib.hasSuffix ".txt" file) (builtins.attrNames vectorFiles));
      # A step: SCRIPT (with solve.sh, which it sources, form.lua and smtlib.lua,
      # which check a lemma's form, and the scripts named in extra) run with OUT
      # and ARGS.
      proofStep = name: script: extra: args: env:
        let
          scripts = pkgs.lib.fileset.toSource {
            root = ./tests/proofs;
            fileset = pkgs.lib.fileset.unions (map (file: ./tests/proofs + "/${file}") ([ "solve.sh" "form.lua" "smtlib.lua" script ] ++ extra));
          };
        in pkgs.runCommand "core_math_rs-proof-${name}" ({
          nativeBuildInputs = [ pkgs.bitwuzla pkgs.cvc5 pkgs.coreutils pkgs.gawk pkgs.gnugrep pkgs.gnused pkgs.luajit ];
        } // env) ''
          bash ${scripts}/${script} "$out" ${pkgs.lib.escapeShellArgs args}
        '';
      # The lemmas a chain lemma follows from: the names of its lines "; by NAME
      # ...", passed to its step as NAME=FILE with chain.lua, which builds its
      # glue (lemma.sh). Each of them is a lemma with a step of its own.
      usedLemmas = file: pkgs.lib.unique (map (line: builtins.head (pkgs.lib.splitString " " (pkgs.lib.removePrefix "; by " line)))
        (builtins.filter (pkgs.lib.hasPrefix "; by ") (pkgs.lib.splitString "\n" (builtins.readFile (proofFile file)))));
      chainArgs = file: map (used: "${used}=${proofQuery "${used}.smt2"}") (usedLemmas file);
      chainScripts = file: if usedLemmas file == [ ] then [ ] else [ "chain.lua" ];
      lemmaSteps = pkgs.lib.genAttrs lemmaNames (name:
        proofStep "lemma-${name}" "lemma.sh" (chainScripts "${name}.smt2")
          ([ name "${proofQuery "${name}.smt2"}" ] ++ chainArgs "${name}.smt2") { });
      # A control with rejects runs lemma.sh on its altered lemma.
      controlSteps = map (control:
        proofStep "control-${control.name}" "control.sh"
          (if control ? rejects then [ "lemma.sh" ] ++ chainScripts control.lemma else [ ])
          ([ control.name control.lemma "${proofFile control.lemma}" ]
            ++ (if control ? rejects then chainArgs control.lemma else [ ]))
          { inherit (control) old new; assume = control.assume or ""; rejects = control.rejects or ""; })
        proofControls;
      # Every lemma has a control the solvers refute (one without rejects).
      uncontrolledLemmas = builtins.filter (name:
        !(builtins.any (control: control.lemma == "${name}.smt2" && !(control ? rejects)) proofControls))
        lemmaNames;
      # A family's lemmas: FAMILY.smt2 for lines of the mode "any", otherwise
      # FAMILY_MODE.smt2 for each directed mode.
      vectorSteps = pkgs.lib.genAttrs vectorFamilies (family:
        let
          lemmas = if proofFiles ? "${family}.smt2" then [ "any=${proofQuery "${family}.smt2"}" ]
            else map (mode: "${mode}=${proofQuery "${family}_${mode}.smt2"}") [ "upward" "downward" "towardzero" ];
          vectors = builtins.path { path = ./tests/proofs/vectors + "/${family}.txt"; name = "${family}.txt"; };
        in proofStep "vectors-${family}" "vectors.sh" [ ] ([ family "${vectors}" ] ++ lemmas) { });
      # The fallback lemmas: those with a line "; fallback: REASON". They are
      # proven in full as the oracle of a narrower lemma that replaced them in
      # the default proof (README, Proofs). Everything that belongs to them (a
      # control of such a lemma, a vector family whose lemmas they are) is the
      # fallback too: checks.proofs, hence ./test and nix flake check, leave
      # them out, and proofsFallback (below) builds them, anchors included
      # (checks.anchors reads every lemma).
      isFallbackLemma = name:
        pkgs.lib.hasInfix "\n; fallback: " ("\n" + builtins.readFile (proofFile "${name}.smt2"));
      fallbackLemmaNames = builtins.filter isFallbackLemma lemmaNames;
      defaultLemmaNames = builtins.filter (name: !isFallbackLemma name) lemmaNames;
      isFallbackFamily = family: isFallbackLemma (if proofFiles ? "${family}.smt2" then family else "${family}_upward");
      fallbackFamilies = builtins.filter isFallbackFamily vectorFamilies;
      defaultFamilies = builtins.filter (family: !isFallbackFamily family) vectorFamilies;
      controlPairs = pkgs.lib.zipListsWith (control: step: { inherit control step; }) proofControls controlSteps;
      controlsOfLemmas = names: map (pair: pair.step)
        (builtins.filter (pair: builtins.elem (pkgs.lib.removeSuffix ".smt2" pair.control.lemma) names) controlPairs);
      # A default lemma follows from default lemmas only.
      defaultChainsHold = pkgs.lib.all (name: pkgs.lib.all (used: !isFallbackLemma used) (usedLemmas "${name}.smt2")) defaultLemmaNames;
      # The proof of a set of lemmas: their summaries, then their controls' and vector families'.
      proofSummary = outName: names: families:
        pkgs.runCommand outName { } ''
          set -o pipefail
          mkdir -p "$out"
          {
            ${pkgs.lib.concatMapStrings (name: "cat ${lemmaSteps.${name}}/summary.txt\n") names}
            ${pkgs.lib.concatMapStrings (step: "cat ${step}/summary.txt\n") (controlsOfLemmas names)}
            ${pkgs.lib.concatMapStrings (family: "cat ${vectorSteps.${family}}/control.txt\n") families}
            cat ${pkgs.lib.concatMapStringsSep " " (family: "${vectorSteps.${family}}/vectors.txt") families} |
              LC_ALL=C sort
          } | tee "$out/summary.txt"
        '';
      # What the coverage check reads: the exports, the README and the generator.
      coverageSource = pkgs.lib.fileset.toSource {
        root = ./.;
        fileset = pkgs.lib.fileset.unions [ ./src ./tools ./README.md ];
      };
      cargoSetup = ''
        export HOME="$TMPDIR"
        export CARGO_HOME="$TMPDIR/cargo"
        export CARGO_TARGET_DIR="$TMPDIR/target"
        mkdir -p "$CARGO_HOME"
        cat > "$CARGO_HOME/config.toml" <<'TOML'
        [source.crates-io]
        replace-with = "vendored"
        [source.vendored]
        directory = "${vendor}"
        TOML
      '';
      tools = [ rust pkgs.gcc pkgs.coreutils pkgs.gawk pkgs.gnugrep pkgs.gnused pkgs.diffutils ];
      # The targets ExNative compiles programs for. The library must build for
      # each without assuming x86-64-v3 or a fused multiply-add instruction:
      # baseline x86-64 has none and takes libm::fma (src/fma.rs).
      exnativeTargets = [
        "x86_64-unknown-linux-musl"
        "aarch64-unknown-linux-musl"
        "aarch64-apple-darwin"
        "x86_64-pc-windows-gnu"
        "aarch64-pc-windows-gnullvm"
        "wasm32-wasip1"
      ];
      crossRust = rust.override { targets = exnativeTargets; };
      benchmark = pkgs.writeShellApplication {
        name = "core-math-benchmark";
        runtimeInputs = tools ++ [ pkgs.jq pkgs.util-linux ];
        text = ''
          exec bash ${./benchmarks/math/run.sh} \
            ${self} ${coreMathSource} ${./benchmarks/math/perf.c} ${vendor} "$@"
        '';
      };
      # The binary32 functions' benchmark (benchmarks/math/run32.sh), run as ./bm32.
      benchmark32 = pkgs.writeShellApplication {
        name = "core-math-benchmark32";
        runtimeInputs = tools ++ [ pkgs.jq pkgs.util-linux ];
        text = ''
          exec bash ${./benchmarks/math/run32.sh} \
            ${self} ${coreMathSource} ${./benchmarks/math/perf32.c} ${vendor} "$@"
        '';
      };
      # The binary16 functions' benchmark (benchmarks/math/run16.sh), run as ./bm16.
      benchmark16 = pkgs.writeShellApplication {
        name = "core-math-benchmark16";
        runtimeInputs = tools ++ [ pkgs.jq pkgs.util-linux ];
        text = ''
          exec bash ${./benchmarks/math/run16.sh} \
            ${self} ${coreMathSource} ${./benchmarks/math/perf16.c} ${vendor} "$@"
        '';
      };
    in {
      packages.${system}.default = pkgs.runCommand "core_math_rs-0.1.0" {
        nativeBuildInputs = tools ++ [ pkgs.jq ];
      } ''
        ${cargoSetup}
        cd ${librarySource}
        # Keep complete metadata in the rlib for separately compiled consumers.
        RUSTFLAGS="-C target-cpu=x86-64-v3 -Zembed-metadata=yes" cargo build --target x86_64-unknown-linux-musl \
          --release --lib --offline --frozen --message-format=json > "$TMPDIR/artifacts.jsonl"
        library=$(jq -er 'select(.reason == "compiler-artifact" and .target.name == "core_math_rs")
          | .filenames[] | select(endswith(".rlib"))' "$TMPDIR/artifacts.jsonl")
        install -Dm644 "$library" "$out/lib/libcore_math_rs.rlib"
        jq -r 'select(.reason == "compiler-artifact" and .target.name == "libm")
          | .filenames[] | select(endswith(".rlib"))' "$TMPDIR/artifacts.jsonl" |
          while IFS= read -r dependency; do
            install -Dm644 "$dependency" "$out/lib/''${dependency##*/}"
          done
        install -Dm644 LICENSE "$out/share/doc/core_math_rs/LICENSE"
        install -Dm644 NOTICE "$out/share/doc/core_math_rs/NOTICE"
      '';

      checks.${system} = {
        benchmark = let
          source = pkgs.lib.fileset.toSource {
            root = ./.;
            fileset = pkgs.lib.fileset.unions [
              ./Cargo.toml ./Cargo.lock ./src ./examples ./tests/support ./benchmarks/math
            ];
          };
        in pkgs.runCommand "core-math-benchmark-check" {
          nativeBuildInputs = tools ++ [ pkgs.jq ];
        } ''
          ${cargoSetup}
          nice -n 19 ${pkgs.util-linux}/bin/ionice -c 3 bash ${./benchmarks/math/check.sh} ${source} ${coreMathSource}
        '';
        ir = import ./tools/ir/check.nix {
          inherit pkgs tools cargoSetup librarySource;
          proofs = ./tests/proofs;
        };
        # The pilot's two integer identities and the Rust/Rattle source
        # comparison. The research compiler stays outside the dependency tree.
        quadrant = pkgs.runCommand "core_math_rs-quadrant" {
          nativeBuildInputs = [ pkgs.bitwuzla pkgs.cvc5 ];
        } ''
          set -eo pipefail
          bash ${./tests/rattle}/check.sh ${./src/sinpi/sincosn.rs} \
            ${./src/sinpi/mod.rs} ${./src/cospi/mod.rs} | tee "$out"
        '';
        # The library for every ExNative target, at each target's baseline CPU.
        # An rlib needs no linker; gcc builds and links libm's build script for
        # the host.
        targets = pkgs.runCommand "core_math_rs-targets" {
          nativeBuildInputs = [ crossRust pkgs.gcc pkgs.coreutils pkgs.jq ];
        } ''
          set -o pipefail
          ${cargoSetup}
          cd ${librarySource}
          mkdir -p "$out"
          pids=()
          for target in ${pkgs.lib.escapeShellArgs exnativeTargets}; do
            (
              CARGO_TARGET_DIR="$TMPDIR/target-$target" cargo build --target "$target" --release --lib --offline --frozen \
                --message-format=json > "$TMPDIR/$target.jsonl"
              jq -e 'select(.reason == "compiler-artifact" and .target.name == "core_math_rs")
                | .filenames[] | select(endswith(".rlib"))' "$TMPDIR/$target.jsonl" >/dev/null
            ) &
            pids+=("$!")
          done
          failed=0
          for pid in "''${pids[@]}"; do wait "$pid" || failed=1; done
          ((failed == 0)) || exit 1
          for target in ${pkgs.lib.escapeShellArgs exnativeTargets}; do
            printf '%s: library built\n' "$target" | tee -a "$out/targets.txt"
          done
          # The binary16 functions are behind the `f16` feature (Rust's `f16` is unstable): the library
          # builds with it as well. Only the host target is built so far: the others are not yet tried
          # with the feature (docs/plan_context/binary16.md).
          target=x86_64-unknown-linux-musl
          cargo build --target "$target" --release --lib --features f16 --offline --frozen \
            --message-format=json > "$TMPDIR/$target-f16.jsonl"
          jq -e 'select(.reason == "compiler-artifact" and .target.name == "core_math_rs")
            | .filenames[] | select(endswith(".rlib"))' "$TMPDIR/$target-f16.jsonl" >/dev/null
          printf '%s: library built with the f16 feature\n' "$target" | tee -a "$out/targets.txt"
        '';

        # Every table of src regenerated from the pinned C (tools/tables), a
        # byte-for-byte match with the committed files, and its controls.
        # luajit runs the generator; rustfmt (in the toolchain) formats its
        # output as `cargo fmt` does; gcc gives the reference value of every
        # floating literal.
        tables = pkgs.runCommand "core_math_rs-tables" {
          nativeBuildInputs = tools ++ [ pkgs.luajit pkgs.findutils ];
        } ''
          set -o pipefail
          mkdir -p "$out"
          bash ${./tests/core-math/tables.sh} ${tablesSource} ${coreMathSource} "$out"
        '';

        # The README coverage table against the pinned C functions and the
        # crate exports (tools/coverage), and its controls.
        coverage = pkgs.runCommand "core_math_rs-coverage" {
          nativeBuildInputs = tools ++ [ pkgs.luajit pkgs.findutils ];
        } ''
          set -o pipefail
          mkdir -p "$out"
          bash ${./tests/core-math/coverage.sh} ${coverageSource} ${coreMathSource} "$out"
        '';

        # The lemmas of tests/proofs (the port's own rounding reasoning, such as
        # the biased sums of cbrt and rsqrt) proven by two independent SMT
        # solvers, their controls refuted and their vectors confirmed, each in
        # a step of its own (proofStep above); check.sh holds the lemmas'
        # anchors to the source. The summary lists the lemmas, the controls
        # (those of controls.nix, then each vector family's) and the vectors.
        proofs =
          assert pkgs.lib.assertMsg (defaultLemmaNames != [ ] && defaultFamilies != [ ]) "tests/proofs: no lemma or no vectors";
          assert pkgs.lib.assertMsg defaultChainsHold "tests/proofs: a default lemma follows from a fallback lemma";
          assert pkgs.lib.assertMsg (pkgs.lib.allUnique (map (control: control.name) proofControls))
            "tests/proofs/controls.nix: two controls of one name";
          assert pkgs.lib.assertMsg (uncontrolledLemmas == [ ])
            "tests/proofs/controls.nix: no control the solvers refute for ${pkgs.lib.concatStringsSep ", " uncontrolledLemmas}";
          proofSummary "core_math_rs-proofs" defaultLemmaNames defaultFamilies;

        # Every anchored line of the lemmas of tests/proofs is in the source
        # (tests/proofs/anchors.sh).
        anchors = pkgs.runCommand "core_math_rs-anchors" { nativeBuildInputs = [ pkgs.luajit ]; } ''
          set -o pipefail
          mkdir -p "$out"
          bash ${anchorsSource}/tests/proofs/anchors.sh ${anchorsSource} | tee "$out/anchors.txt"
        '';

        # The crate against CORE-MATH's C (tests/core-math/check.sh), and the
        # packaged library from a consumer's side. It reads the crate, its tests
        # and the C only: no lemma and no documentation, so neither a proof
        # edit nor a README edit reruns it.
        oracle = pkgs.runCommand "core_math_rs-oracle" {
          nativeBuildInputs = tools;
          # The test-only MPFR program (tests/mpfr/atan2.c) is built in the check.
          buildInputs = [ pkgs.mpfr pkgs.gmp ];
        } ''
          set -o pipefail
          ${cargoSetup}
          mkdir -p "$out"
          packaged=${self.packages.${system}.default}/lib
          rustc --edition 2024 --target x86_64-unknown-linux-musl -C target-cpu=x86-64-v3 \
            --extern core_math_rs="$packaged/libcore_math_rs.rlib" -L dependency="$packaged" \
            ${./tests/packaged/consumer.rs} -o "$TMPDIR/consumer"
          "$TMPDIR/consumer"
          # The library's output carries the license and the CORE-MATH notices
          # that the check below holds NOTICE to.
          for file in LICENSE NOTICE; do
            cmp ${self.packages.${system}.default}/share/doc/core_math_rs/$file ${qualificationSource}/$file
          done
          bash ${./tests/core-math/notices.sh} ${qualificationSource} ${coreMathSource} | tee "$out/notices.txt"
          # The Nix daemon sets its own scheduling priority. Lower the priority
          # of the long oracle run and its compiler processes inside the build.
          nice -n 19 ${pkgs.util-linux}/bin/ionice -c 3 bash ${./tests/core-math/check.sh} ${qualificationSource} ${coreMathSource} "$out" | tee "$out/summary.txt"
        '';

        # The whole check (./test): the oracle's output, with the checks it
        # does not need to run. Each part is built on its own, so an edit
        # reruns only the parts that read what it changed.
        test = pkgs.runCommand "core_math_rs-test" { } ''
          mkdir -p "$out"
          cp -r ${self.checks.${system}.oracle}/. "$out"
          chmod -R u+w "$out"
          # The library builds for every ExNative target (checks.targets).
          cp ${self.checks.${system}.targets}/targets.txt "$out/targets.txt"
          # Every table is the pinned C's (checks.tables).
          cp ${self.checks.${system}.tables}/tables.txt "$out/tables.txt"
          # The README coverage table is the C functions and exports (checks.coverage).
          cp ${self.checks.${system}.coverage}/coverage.txt "$out/coverage.txt"
          # The lemmas of tests/proofs hold (checks.proofs), and their anchors are
          # in the source (checks.anchors).
          cp ${self.checks.${system}.anchors}/anchors.txt "$out/anchors.txt"
          cp ${self.checks.${system}.proofs}/summary.txt "$out/proofs.txt"
          cp ${self.checks.${system}.benchmark}/benchmark.txt "$out/benchmark.txt"
          cp ${self.checks.${system}.ir}/summary.txt "$out/ir.txt"
          cp ${self.checks.${system}.quadrant} "$out/quadrant.txt"
        '';
      };

      # The pinned toolchain and the C compiler, for focused checks while
      # editing (`nix develop -c cargo test --test known`); ./test stays the
      # complete check.
      devShells.${system}.default = pkgs.mkShell {
        packages = tools ++ [ pkgs.jq pkgs.luajit ];
        CORE_MATH_SRC = coreMathSource;
        # Headers and libraries of the test-only MPFR program (tests/mpfr/atan2.c).
        buildInputs = [ pkgs.mpfr pkgs.gmp ];
      };

      # Each step of checks.proofs on its own, for a focused build of one lemma,
      # control or vector family, and each lemma's query.
      legacyPackages.${system} = {
        # The fallback lemmas' proof (nix build .#proofsFallback), outside checks.
        proofsFallback = proofSummary "core_math_rs-proofs-fallback" fallbackLemmaNames fallbackFamilies;
        proofSteps = {
          lemmas = lemmaSteps;
          controls = builtins.listToAttrs (map (step: { name = step.name; value = step; }) controlSteps);
          vectors = vectorSteps;
          queries = pkgs.lib.genAttrs lemmaNames (name: proofQuery "${name}.smt2");
        };
      };

      # One attribute set: two dynamic attributes apps.${system}.NAME would define
      # apps.${system} twice, which Nix refuses when apps is evaluated.
      apps.${system} = {
        benchmark = {
          type = "app";
          program = "${benchmark}/bin/core-math-benchmark";
        };
        benchmark32 = {
          type = "app";
          program = "${benchmark32}/bin/core-math-benchmark32";
        };
        benchmark16 = {
          type = "app";
          program = "${benchmark16}/bin/core-math-benchmark16";
        };
      };
    };
}

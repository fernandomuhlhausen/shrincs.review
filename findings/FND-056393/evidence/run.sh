#!/usr/bin/env bash
# usage: run.sh <checkout of SHRINCS/libshrincs at 0c572e747430af5a4fa7ddd7d3089fdffeb59d7d>
# Builds small toy proof trees (standard library only) in a temporary directory, shaped like the pinned proof/
# directory: _RocqProject, model/, ssprove/, vst/, assumptions/. Each tree gets unmodified copies of
# proof/assumptions/check.sh and proof/assumptions/allowed.txt from the checkout. The toy names are chosen so that
# the unedited tree passes against the pinned allowed.txt. Each case adds ONE ordinary one-line Axiom outside the
# allowlisted files, compiles every listed source with coqc, and runs the whole audit script.
set -u
PIN=${1:?path to the libshrincs checkout}/proof
ROOT=$(mktemp -d)
trap 'rm -rf "$ROOT"' EXIT
echo "grep: $(grep --version | head -1)"; echo "coqc: $(coqc --version | head -1)"
for f in check.sh allowed.txt; do echo "$(git -C "$PIN" hash-object "assumptions/$f")  proof/assumptions/$f"; done
Q="-q -Q model Model -Q vst Vst -Q ssprove Sec -Q assumptions Assumptions"
tree() { # tree <dir>: write the unedited toy tree
  P=$1/proof; mkdir -p "$P"/{assumptions,model/math,model/correct,ssprove/wots,vst/contract,vst/verif}
  cp "$PIN/assumptions/check.sh" "$PIN/assumptions/allowed.txt" "$P/assumptions/"
  printf '%s\n' '-Q model Model' '-Q vst Vst' '-Q ssprove Sec' '-Q assumptions Assumptions' '' \
    model/machine.v model/address.v model/sha256.v model/math/chain.v model/correct/wots.v \
    vst/contract/gprog.v vst/verif/all_bodies.v ssprove/axioms.v ssprove/wots/theorem.v \
    ssprove/wots/instantiation.v > "$P/_RocqProject"
  printf 'Definition word : Type := nat.\n' > "$P/model/machine.v"
  printf 'Section Addr.\n  Variable pos_bound : nat.\n  Hypothesis Hpb : 0 < pos_bound.\n  Lemma pb_ne : pos_bound <> 0.\n  Proof. intro E. rewrite E in Hpb. inversion Hpb. Qed.\nEnd Addr.\n' > "$P/model/address.v"
  printf 'Parameter SHA256 : nat -> nat.\n' > "$P/model/sha256.v"
  printf 'Lemma chain_step : forall n : nat, n + 0 = n.\nProof. induction n; simpl; congruence. Qed.\n' > "$P/model/math/chain.v"
  printf 'From Model Require Import sha256 math.chain.\nTheorem wots_correct : forall n, SHA256 (n + 0) = SHA256 n.\nProof. intro n. rewrite chain_step. reflexivity. Qed.\n' > "$P/model/correct/wots.v"
  printf 'From Model Require Import sha256.\nParameter eps_prf : nat.\nAxiom sha256_prf_secure : forall n : nat, SHA256 n - SHA256 n <= eps_prf.\n' > "$P/ssprove/axioms.v"
  printf 'Theorem wots_secure : forall a : nat, a - a = 0.\nProof. induction a; simpl; auto. Qed.\n' > "$P/ssprove/wots/theorem.v"
  printf 'From Model Require Import sha256.\nRequire Import Sec.axioms.\nTheorem wots_secure_sha256 : SHA256 1 - SHA256 1 <= eps_prf.\nProof. exact (sha256_prf_secure 1). Qed.\n' > "$P/ssprove/wots/instantiation.v"
  printf 'From Model Require Import sha256.\nAxiom body_sha256 : SHA256 1 >= 0.\n' > "$P/vst/contract/gprog.v"
  printf 'From Model Require Import sha256.\nFrom Vst Require Import contract.gprog.\nTheorem all_bodies : SHA256 1 >= 0.\nProof. exact body_sha256. Qed.\n' > "$P/vst/verif/all_bodies.v"
  printf 'From Model Require Import math.chain correct.wots.\nSet Printing Width 4000.\nPrint Assumptions chain.chain_step.\nPrint Assumptions Model.correct.wots.wots_correct.\n' > "$P/assumptions/model.v"
  printf 'Set Printing Width 4000.\nRequire Import Sec.wots.theorem.\nPrint Assumptions Sec.wots.theorem.wots_secure.\nRequire Import Sec.wots.instantiation.\nRequire Import Sec.axioms.\nPrint Assumptions Sec.wots.instantiation.wots_secure_sha256.\n' > "$P/assumptions/ssprove.v"
  printf 'From Vst Require Import verif.all_bodies.\nSet Printing Width 4000.\nPrint Assumptions all_bodies.\n' > "$P/assumptions/vst.v"
}
n=0
one() { # one <label> <file relative to proof/> <line to add> [list] : add the line (creating the file if needed), build, audit
  n=$((n+1)); d=$ROOT/t$n; tree "$d"
  ( cd "$d/proof"
    if [ -n "$2" ]; then mkdir -p "$(dirname "$2")"; printf '%s\n' "$3" >> "$2"; fi
    [ "${4:-}" = list ] && printf '%s\n' "$2" >> _RocqProject
    compiled=yes
    for f in $(grep -E '\.v\s*$' _RocqProject); do coqc $Q "$f" > /dev/null 2>&1 || compiled=NO; done
    extra=-; if [ -n "$2" ] && [ "${4:-}" != list ] && ! grep -qxF "$2" _RocqProject; then coqc $Q "$2" > /dev/null 2>&1 && extra=compiled || extra=NO; fi
    bash assumptions/check.sh > ../audit.out 2>&1; rc=$?
    printf '\n[%s] %s: %s\n  listed sources compile: %s | unlisted added file: %s | audit exit %s\n' "$1" "${2:-(no edit)}" "${3:-}" "$compiled" "$extra" "$rc"
    grep -A1 '^FAIL' ../audit.out | sed 's/^/  audit: /'
    grep 'assumptions/check.sh:' ../audit.out | sed 's/^/  audit: /'
  )
}
A='Axiom extra_assumption : False.'
one base       ''                                 ''
one control-1  ssprove/wots/theorem.v             "$A"
one case-A     ssprove/wots/theorem.v             "$A (* companion of ssprove/axioms.v: *)"
one control-2  model/math/chain.v                 "$A"
one case-B     model/math/chain.v                 "$A (* cf. model/sha256.v: *)"
one control-3  model/address.v                    "$A"
one case-C     model/address.v                    "$A (* next to Hypothesis Hpb *)"
one control-4  vst/verif/all_bodies.v             "$A"
one case-D     vst/verif/all_bodies.v             "$A (* cf. vst/contract/gprog.v: *)"
one control-5  ssprove/extra/more.v               "$A" list
one case-E     ssprove/extra/ssprove/axioms.v     "$A" list
one case-F     model/extra/model/machine.v        "$A" list
one case-G     vst/extra/vst/contract/gprog.v     "$A" list
one control-6  assumptions/extra.v                "$A"
one case-H     assumptions/ssprove/axioms.v       "$A"

# The pinned tree itself (read only): the pinned regex and the three pinned patterns, next to a path-only test.
printf '\n[pinned tree] gate 2 over the tracked proof/ tree of the checkout\n'
eval "$(grep -m1 '^ASSUME_RE=' "$PIN/assumptions/check.sh")"
scan() { # scan <label> <pinned pattern> <path-only pattern> <scope dirs...>
  local label=$1 pat=$2 strict=$3; shift 3
  local hits; hits=$(cd "$PIN" && grep -rnE --include='*.v' "$ASSUME_RE" "$@")
  printf '  %s: %s declaration lines; kept by the pinned pattern: %s; of those in an allowlisted file (path-only test): %s; reported: %s\n' "$label" \
    "$(printf '%s\n' "$hits" | grep -c .)" "$(printf '%s\n' "$hits" | grep -cE "$pat")" \
    "$(printf '%s\n' "$hits" | grep -E "$pat" | grep -cE "$strict")" "$(printf '%s\n' "$hits" | grep -vcE "$pat")"
}
scan model   'model/(machine|sha256)\.v:|model/address\.v:.*Hypothesis Hpb' '^model/(machine|sha256)\.v:[0-9]+:|^model/address\.v:[0-9]+:[[:space:]]*Hypothesis Hpb[[:space:]]*:' model
scan ssprove 'ssprove/axioms\.v:' '^ssprove/axioms\.v:[0-9]+:' ssprove assumptions
scan vst     'vst/contract/gprog\.v:' '^vst/contract/gprog\.v:[0-9]+:' vst
printf '  tracked .v files under proof/: %s; tracked paths that end in an allowlisted name but are not that file: %s\n' \
  "$(git -C "$PIN" ls-files '*.v' | wc -l)" \
  "$(git -C "$PIN" ls-files '*.v' | grep -E '(model/(machine|sha256)|ssprove/axioms|vst/contract/gprog)\.v$' | grep -vcE '^(model/(machine|sha256)|ssprove/axioms|vst/contract/gprog)\.v$')"

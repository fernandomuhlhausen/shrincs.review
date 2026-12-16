# Third-party material: attribution and license record

Everything in this repository is MIT-licensed project work (C2, C10, REQ-1319). **Nothing upstream is vendored**
(the one first-party exception, `shrincsnet/bitcoin-dev`, is described next). Third-party code the built site serves
comes from pinned npm packages; see "Shipped in the site" below.
Every SHRINCS-related artifact below is *linked and pinned* by full commit hash in `baseline/R0/`. No upstream
files, generated `V-up` test-vector rows, PDFs, proofs or images are committed to git (C17, REQ-314, REQ-334).
Upstream code runs only inside isolated, no-network CI runners at build time.

Attribution lines use the templates of docs/02 §3.3 (our own wording, MIT).

## First party: `shrincsnet/bitcoin-dev` (owner decision 2026-12-11, ADR 0023)

`shrincsnet/bitcoin-dev` (the SHRINCSNET node, `PIN-R1-net-node`, `first_party: true`) is the organisation's own code,
not an upstream third party, so the no-vendoring and quotation limits above and in protocol F6 / 6.7 do not apply to
it (protocol 0.3.0 section 2.3). Its own licence applies: MIT (Bitcoin Core). Practical effect:

- its vectors, tests and code excerpts may be copied into findings, evidence and nodes with Template C attribution
  naming the repository, the full commit and the path;
- files it itself copied from SHRINCS upstream keep their upstream licence notice and are copied only with it intact.
  Example: `test/functional/test_framework/crypto/shrincs.py`, a copy of `impl/shrincs.py`, marked
  `CC0-1.0 OR MIT` from upstream. Quoting the *upstream* original (`SHRINCS/shrincs-bip`) stays under the limits
  below;
- nothing else is exempt. `shrincsnet/rust-miniscript-dev`, `shrincsnet/bdk-dev` and `shrincsnet/mempool` stay
  link-and-pin sources under the limits below, like every `SHRINCS/*` repository.

## Baseline R4 (2026-12-14, ADR 0046)

The active baseline is R4 (`baseline/R4/`), carrying forward every R3 pin unchanged and adding/promoting `SHRINCS/libshrincs`:

- `PIN-R4-libshrincs` promotes `SHRINCS/libshrincs` (`e33b4a62a686330f68b043e1c75ff70deeb8db71`) to a Tier-1 primary cross-review target with 42 verified C, Rocq, audit and test blobs under its stated `MIT` licence (Copyright (c) 2026 `remix7531`, Template C). CompCert and VST libraries remain excluded from our CI by default (Q-L3).
- `PIN-R4-libshrincs-tutorial` (`0c572e747430af5a4fa7ddd7d3089fdffeb59d7d`, branch `tutorial`), `PIN-R4-libshrincs-hgrind` (`db679c5747bb63d21c9f4e6859b92b4729a0b672`, open `SHRINCS/libshrincs PR 1`) and `PIN-R4-libshrincs-full` (`8d3798fe60f03e12ad71669e55e1e993d7737029`, branch `ssprove/shrincs-rom`) pin companion branches of `SHRINCS/libshrincs` under the same `MIT` repository licence and link-and-pin rules (no upstream files copied).

## Baseline R3 (2026-12-14, ADR 0045)

Changes from R1/R2 (carried forward into R4):

- `PIN-R3-bip` (carried as `PIN-R4-bip`) makes the BIP submission (`SHRINCS/bips` at `7bfbd444c4dd8b3899413509b4c0fec5a5c3a1de`, head of `bitcoin/bips PR 2407`) the primary specification source document: `bip-XXXX.md` declares `CC0-1.0 OR MIT` (300/800 words, Template A); its copied `bip-XXXX/impl/shrincs.py` and `bip-XXXX/docs/state.md` carry no standalone licence header (50/150 words).
- `PIN-R3-bip-src`, `PIN-R3-bip-impl` and `PIN-R3-bip-vectors` (carried into R4) advance `SHRINCS/shrincs-bip` 7 commits to `aba7b302fbd97059a52f06c3feb2acde9d3f56e0` under the same licence treatment as R1 (`SHRINCS.md` `CC0-1.0 OR MIT`, 300/800 words; `impl/shrincs.py`, `docs/state.md` and `tools/*` unlicensed, 50/150 words).

## Baseline R1 (2026-12-11, ADR 0021)

At R1 (`baseline/R1/`), the attribution lines and licence notes of each R1 pin are in its pin
file. The R0 record below is unchanged and still governs quotations cited at R0. Changes at R1:

- At `SHRINCS/shrincs-bip` `4a01ad55578d83931ffa4b29f6a8931691725a12`, `SHRINCS.md` still declares `CC0-1.0 OR MIT`
  (line 13), but its Copyright section (line 3402) now covers "This document" only and no longer names the reference
  code. `impl/shrincs.py` has no licence header. **`PIN-R1-bip-impl` is therefore treated as unlicensed (50/150
  words)** until the owner decides otherwise; `SHRINCS.md` keeps the 300/800 limits.
- `bitcoin/bips` PR 2407 (`PIN-R1-bip-pr`): `bip-XXXX.md` declares `CC0-1.0 OR MIT`; its copied implementation and
  state guide follow the canonical pin.
- As-deployed lane: `shrincsnet/bitcoin-dev` MIT (Template C); `shrincsnet/rust-miniscript-dev` CC0-1.0 (Template C);
  `shrincsnet/bdk-dev` and `shrincsnet/mempool` have no licence asserted by GitHub (`NOASSERTION`), so 50/150 words
  and Template A; the mempool fork is never vendored or adapted (upstream mempool is AGPL-3.0).

## R0

## Recognised in-document grant: `CC0-1.0 OR MIT`

`SHRINCS.md` in `SHRINCS/shrincs-bip` at `5a6878a03bb9e7be713b310f3d7ca31d8a05ec14` declares the licence
`CC0-1.0 OR MIT` in its header (line 13). Its Copyright section (line 3269) applies that grant to the document
and to "the SHRINCS reference code", which covers `impl/shrincs.py` (PIN-R0-bip-impl). The repository has no
LICENSE file and the GitHub API reports no licence. This project formally recognises the grant (Q-B3) while keeping
strict no-vendoring hygiene (C17). Practical effect:

- attributed quotations from `SHRINCS.md` and `impl/shrincs.py` of at most 300 words each and 800 words per
  finding or node, in a blockquote or fenced quote followed by Template A (REQ-314);
- our clean executable model may follow the spec text without copyright taint (REQ-337).

`CHECKSIGMUX` (PIN-R0-csm) carries an in-document BSD-3-Clause notice and is quoted under the same 300/800 limits
with Template A, naming BSD-3-Clause and implying no endorsement.

**BSD-3-Clause terms for quotations from CHECKSIGMUX.** `leaf-version-0xc2.mediawiki` and
`schnorr-bip340.mediawiki` in `pqc-workgroup/CHECKSIGMUX` at `81bcdb2182341e15ad38089888eac635d4da228413d8a03e904558b90e5d54b6`
(PIN-R0-csm to PIN-R4-csm) name their author as conduition and state the licence as BSD-3-Clause, with no separate
copyright line. Quotations from them in this repository are redistributed under these terms:

```text
Redistribution and use in source and binary forms, with or without modification, are permitted provided that the
following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following
   disclaimer.
2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the
   following disclaimer in the documentation and/or other materials provided with the distribution.
3. Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote
   products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES,
INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY,
WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

**Which files a licence covers (`license_paths`).** A pin's `license` is what the upstream repository states, but a
statement can cover only some of the pinned files. The pin's `license_paths` lists the files it covers; the checker
quotes every other file of that pin, and any attribution that names no file, under the unlicensed limits (50/150
words). At `5a6878a0` (`SHRINCS/shrincs-bip`) and `f3991612` (`SHRINCS/bips`) the Copyright section covers "this
document and the SHRINCS reference code"; from `4a01ad55` on (including `aba7b302` and `7bfbd444`, pinned in R4) it
says only "this document", so there the reference code, `docs/state.md`, `README.md` and `tools/*` are unlicensed.
Each `CC0-1.0 OR MIT` and `BSD-3-Clause` pin lists its covered files accordingly (audited 2026-12-16 against the
pinned commits).

Files in `SHRINCS/shrincs-bip` without their own statement (`docs/state.md`, `gen_test_vectors.py`, `tests/**`,
scripts) are treated as unlicensed: at most 50 words per quotation and 150 per node, Template A.
CC BY 4.0 sources (`sa`, `sa-lean-1`, `sa-lean-2`) are limited to 50/150 words and always use Template B; their
Lean code is referenced by imported identifier only and never pasted or adapted.

## Template A: link-and-pin, in-document licence or no licence

- **PIN-R0-bip** (`CC0-1.0 OR MIT`): Quoted from `SHRINCS/shrincs-bip` at commit `5a6878a03bb9e7be713b310f3d7ca31d8a05ec14`, `SHRINCS.md` lines `<a–b>`, https://github.com/SHRINCS/shrincs-bip/blob/5a6878a03bb9e7be713b310f3d7ca31d8a05ec14/SHRINCS.md. Licensed as stated in that document: `CC0-1.0 OR MIT`. Not copied into this repository.
- **PIN-R0-bip-impl** (`CC0-1.0 OR MIT`): Quoted from `SHRINCS/shrincs-bip` at commit `5a6878a03bb9e7be713b310f3d7ca31d8a05ec14`, `impl/shrincs.py` lines `<a–b>`, https://github.com/SHRINCS/shrincs-bip/blob/5a6878a03bb9e7be713b310f3d7ca31d8a05ec14/impl/shrincs.py. Licensed as stated in that document: `CC0-1.0 OR MIT`. Not copied into this repository.
- **PIN-R0-bip-vectors** (`none`): `SHRINCS/shrincs-bip` at commit `5a6878a03bb9e7be713b310f3d7ca31d8a05ec14`, `gen_test_vectors.py`, https://github.com/SHRINCS/shrincs-bip/blob/5a6878a03bb9e7be713b310f3d7ca31d8a05ec14/gen_test_vectors.py. Licensed as stated in that document: no license stated. Not copied into this repository.
- **PIN-R0-bip-snapshot** (`CC0-1.0 OR MIT`): Quoted from `SHRINCS/bips` at commit `f399161242684e1133a0decfb80d6f14b090a1a9`, `bip-XXXX.md` lines `<a–b>`, https://github.com/SHRINCS/bips/blob/f399161242684e1133a0decfb80d6f14b090a1a9/bip-XXXX.md. Licensed as stated in that document: `CC0-1.0 OR MIT`. Not copied into this repository.
- **PIN-R0-csm** (`BSD-3-Clause`): Quoted from `pqc-workgroup/CHECKSIGMUX` at commit `81bcdb2182341e15ad38089888eac635d4da228413d8a03e904558b90e5d54b6`, `leaf-version-0xc2.mediawiki` lines `<a–b>`, https://github.com/pqc-workgroup/CHECKSIGMUX/blob/81bcdb2182341e15ad38089888eac635d4da228413d8a03e904558b90e5d54b6/leaf-version-0xc2.mediawiki. Licensed as stated in that document: `BSD-3-Clause`. Not copied into this repository.
- **PIN-R0-impl-bench** (`none`): `jonasnick/shrincs-bench` at commit `13dd66d11acad092b0bf2dae64c511eb5570bd67`, https://github.com/jonasnick/shrincs-bench/tree/13dd66d11acad092b0bf2dae64c511eb5570bd67. Licensed as stated in that repository: no license stated. Not copied into this repository.
- **PIN-R0-impl-gsr** (`none`): `bitcoin-gsr/shrincs-gsr` at commit `83ec6cc7f2028736796c44b8cb67019930792ebb`, https://github.com/bitcoin-gsr/shrincs-gsr/tree/83ec6cc7f2028736796c44b8cb67019930792ebb. Licensed as stated in that repository: no license stated. Not copied into this repository.
- **PIN-R0-famB-c** (`none`): `BlockstreamResearch/shrincs-c` at commit `345b0a64ce8d00c16c35952375dea6d13ec48c85`, https://github.com/BlockstreamResearch/shrincs-c/tree/345b0a64ce8d00c16c35952375dea6d13ec48c85. Licensed as stated in that repository: no license stated. Not copied into this repository.
- **PIN-R0-famB-lock** (`none`): `XuJiandong/shrincs-lock` at commit `d9326f524216acf3c6972e82ea600041631efeed`, https://github.com/XuJiandong/shrincs-lock/tree/d9326f524216acf3c6972e82ea600041631efeed. Licensed as stated in that repository: no license stated. Not copied into this repository.
- **PIN-R0-famB-ledger** (`none`): `DmitriiKJ/ledger_shrincs` at commit `197c36ef63aa069c190b3345f74308d382dd31cd`, https://github.com/DmitriiKJ/ledger_shrincs/tree/197c36ef63aa069c190b3345f74308d382dd31cd. Licensed as stated in that repository: no license stated. Not copied into this repository.

## Template B: CC BY 4.0

- **PIN-R0-sa** (`CC-BY-4.0`): SHRINCS security-analysis research drafts by the authors named in the repository README, https://github.com/SHRINCS/Security-Analysis/tree/1507370cb408d53e527c4411de88079adf7f2972, licensed under CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/). Used unmodified (cited by hash; not copied). This project is not endorsed by the authors.
- **PIN-R0-sa-lean-1** (`CC-BY-4.0`): Lean 4 formalisation of the SHRINCS analysis papers by `kevaundray`, https://github.com/kevaundray/SHRINCS-Security-Analysis/tree/70b8733c0252f4f1df34dd5baac0a09eeeb37034, licensed under CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/). Used unmodified (referenced by imported identifier only). This project is not endorsed by the authors.
- **PIN-R0-sa-lean-2** (`CC-BY-4.0`): Lean 4 formalisation of the reprogramming note by `error0024`, https://github.com/SHRINCS/Security-Analysis/tree/3c915682f2332b92809ea1cadaa1004485d59e38, licensed under CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/). Used unmodified (referenced by imported identifier only). This project is not endorsed by the authors.

## Template C: MIT and CC0 dependencies

- **PIN-R0-libshrincs** (`MIT`): `SHRINCS/libshrincs` at `e33b4a62a686330f68b043e1c75ff70deeb8db71`, MIT, Copyright (c) 2026 remix7531.
- **PIN-R0-impl-appliedpqc** (`CC0-1.0`): `AppliedPQC/shrincs-rs` at `e4b37e8c7536ae54f616f55d7e5f73970ad18918`, CC0-1.0 (no conditions; credited as a courtesy).
- **PIN-R0-impl-yuvadm** (`MIT`): `yuvadm/shrincs` at `fa5eb85a664562efc74a50a99b69e4cdf71819ca`, MIT, Copyright (c) as stated in the repository LICENSE.
- **PIN-R0-impl-mpc** (`MIT`): `pGerhart/SHRINCS-MPC` at `431a01456b2376fb9bb0082ba7da2b19af1822e0`, MIT, Copyright (c) as stated in the repository LICENSE.
- **PIN-R0-impl-flockroot** (`MIT AND (MIT OR Apache-2.0)`): `starius/flockroot` at `246f2559e7447f2471f5b0cddfb625232b7ce00d`, MIT, Copyright (c) 2026 Boris Nagaev; and MIT, Copyright (c) 2026 Succinct Labs, Benedikt Bunz and William Wang (also offered under Apache-2.0).
- **PIN-R0-famB-spec** (`CC0-1.0`): `BlockstreamResearch/shrincs-specification` at `85e77944bed51e1f6d1e029827932acda3ab4f83`, CC0-1.0 (no conditions; credited as a courtesy).
- **PIN-R0-famB-cpp** (`CC0-1.0`): `BlockstreamResearch/shrincs-cpp` at `7643d9530c568f8671b21b9502e51bd9722b2e8d`, CC0-1.0 (no conditions; credited as a courtesy).
- **PIN-R0-famB-simplicity** (`CC0-1.0`): `BlockstreamResearch/shrincs-simplicity-verifier` at `9d3791a2331928d6596abf922c5125ffec58aeeb`, CC0-1.0 (no conditions; credited as a courtesy).
- **PIN-R0-famB-rs** (`CC0-1.0`): `XuJiandong/shrincs-rs` at `f597f7990635e626f0d550fd2ef45decfc6fb2c6`, CC0-1.0 (no conditions; credited as a courtesy).
- **PIN-R0-famC-hashsig** (`MIT`): `andrepatta/hashsig` at `da711b11f03c4af0d610996f89848e9e15770b73`, MIT, Copyright (c) as stated in the repository LICENSE.
- **PIN-R0-rel-camus** (`MIT`): `SimsGautam/camus-shrincs-kit` at `dd96cef5daa95d13ab43d02e9665b8ed5e986f7d`, MIT, Copyright (c) as stated in the repository LICENSE.

## Template D: Apache-2.0 (and copyleft courtesy credit)

- **PIN-R0-impl-chialisp** (`Apache-2.0`): `bramcohen/chialisp-shrincs` at `285fd6f38ae30e5a55eb55da69b470e6db193ba8`, Apache License 2.0. NOTICE: see the repository's NOTICE file (if any) at https://github.com/bramcohen/chialisp-shrincs/tree/285fd6f38ae30e5a55eb55da69b470e6db193ba8. No files from it are included in this repository.
- **PIN-R0-impl-rue** (`Apache-2.0`): `Rigidity/rue-shrincs` at `fd732341731364bc2963dcf75276d983432d0a45`, Apache License 2.0. NOTICE: see the repository's NOTICE file (if any) at https://github.com/Rigidity/rue-shrincs/tree/fd732341731364bc2963dcf75276d983432d0a45. No files from it are included in this repository.
- **PIN-R0-famC-quip** (`AGPL-3.0`): `QuipNetwork/hashsigs-rs` at `2aee878ffbe50e43779f0f5b1e2a0af7388a8eee`, GNU Affero General Public License 3.0. Courtesy credit only. No files from it are included in this repository.
- **PIN-R0-rel-golf** (`Apache-2.0`): `Layr-Labs/shrincs.golf` at `23d9989d50adc39d05c9a577c79597e69f78adb3`, Apache License 2.0. NOTICE: see the repository's NOTICE file (if any) at https://github.com/Layr-Labs/shrincs.golf/tree/23d9989d50adc39d05c9a577c79597e69f78adb3. No files from it are included in this repository.
- **PIN-R0-rel-ff** (`Apache-2.0`): `FF-GardenFn/shrincs-plus-research` at `6779a1825a6e96f4cb35b2540c5318064405ee48`, Apache License 2.0. NOTICE: see the repository's NOTICE file (if any) at https://github.com/FF-GardenFn/shrincs-plus-research/tree/6779a1825a6e96f4cb35b2540c5318064405ee48. No files from it are included in this repository.

`famC-quip` is AGPL-3.0: it is listed for inventory only and is never vendored, built or run.

## External citation (not a pin)

- ePrint 2025/2203, https://eprint.iacr.org/2025/2203. Revision, archive URL and PDF SHA-256: unverified, to be
  recorded at bootstrap (metadata block on PIN-R0-bip).

## Toolchains (installed at build time, never vendored)

| Tool | Licence | Use |
|---|---|---|
| Rocq 9.2 | LGPL-2.1 | `rocq-build` / `rocq-check` (LATER) |
| SSProve | MIT | Rocq libraries for game-based proofs (LATER) |
| MathComp | CeCILL-B (unverified) | Rocq libraries (LATER) |
| Lean 4, Mathlib, VCVio | Apache-2.0 | `lean-build` / `lean-check` (LATER) |
| CompCert (`clightgen`), VST | INRIA non-commercial | **Excluded from CI by default** (Q-L3) |

Standards and papers (FIPS 180-4, FIPS 205, RFC 2104, RFC 8017, RFC 8391, RFC 8554, ePrint papers) are cited by
link only.

## Shipped in the site

The built site serves these third-party assets. Each comes from an exact-pinned npm package recorded in `bun.lock`
with its integrity hash, is used unmodified under its own license, and is emitted into `site/dist` by the site build.

| Asset | Version | License | How it is shipped |
|---|---|---|---|
| IBM Plex Sans | @fontsource/ibm-plex-sans 5.3.1 | SIL Open Font License 1.1, Copyright 2019 IBM Corp. | Not committed: `@fontsource/ibm-plex-sans` is an exact pin in `site/package.json` with its integrity hash in `bun.lock`. `site/src/layouts/Base.astro` imports the latin 400, 500, 600 weights and the site build emits those font files into `dist`. The OFL text ships in the package as `LICENSE`. |
| IBM Plex Mono | @fontsource/ibm-plex-mono 5.3.2 | SIL Open Font License 1.1, Copyright 2017 IBM Corp. | Not committed: `@fontsource/ibm-plex-mono` is an exact pin in `site/package.json` with its integrity hash in `bun.lock`. `site/src/layouts/Base.astro` imports the latin 400, 500, 600 weights and the site build emits those font files into `dist`. The OFL text ships in the package as `LICENSE`. |

## Platform dependencies

npm packages used by the platform code keep their own licences inside `node_modules` (installed, not committed);
`bun.lock` pins them.

## Removal requests

If you hold the rights to material quoted in a record here and want it removed or shortened, open an issue on this
repository titled `Removal request: <record ID or path>` that names the material and your claim to it. A maintainer
replaces or shortens the quotation in a pull request. A merged change stays in git history; removing it from history
as well needs a history rewrite, which GitHub's [DMCA takedown process](https://docs.github.com/en/site-policy/content-removal-policies/dmca-takedown-policy)
also covers if you prefer to go through GitHub.

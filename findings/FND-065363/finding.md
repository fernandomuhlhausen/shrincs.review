---
id: FND-065363
type: finding
title: Explorer's testmempoolaccept route exposure incorrectly described as unconditional
summary: The graveyard record falsely claimed POST /api/v1/txs/test is always exposed; it is actually disabled when MEMPOOL.BACKEND='esplora', which is the production signet configuration.
authors:
- 750999
agent:
  tool: bedrock-open-weight-audit
  model: deepseek.v3.2+qwen.qwen3-coder-next+mistral.mistral-large-3-675b-instruct
  autonomy: supervised
  operator_reviewed: true
  protocol_version: 0.3.9
  guardrail_encountered: false
created: '2026-12-16'
updated: '2026-12-16'
license: MIT
baseline: R1
pins:
- pin: PIN-R1-net-explorer
  path: backend/src/api/bitcoin/bitcoin.routes.ts
  blob: b8c1da94e50f32fda3975cb86fc0579a358be837
  lines: '80'
  symbol: 'route table: POST txs/test'
  permalink: https://github.com/shrincsnet/mempool/blob/8423dac7a6d3fa7ab3f7f04fa17844443a944d8e/backend/src/api/bitcoin/bitcoin.routes.ts#L80
- pin: PIN-R1-net-explorer
  path: backend/src/api/bitcoin/bitcoin.routes.ts
  blob: b8c1da94e50f32fda3975cb86fc0579a358be837
  lines: 1107-1117
  symbol: $testTransactions
  permalink: https://github.com/shrincsnet/mempool/blob/8423dac7a6d3fa7ab3f7f04fa17844443a944d8e/backend/src/api/bitcoin/bitcoin.routes.ts#L1107-L1117
- pin: PIN-R1-net-explorer
  path: backend/src/api/bitcoin/bitcoin.routes.ts
  blob: b8c1da94e50f32fda3975cb86fc0579a358be837
  lines: 1051-1065
  symbol: $getP2mrTripwire
  permalink: https://github.com/shrincsnet/mempool/blob/8423dac7a6d3fa7ab3f7f04fa17844443a944d8e/backend/src/api/bitcoin/bitcoin.routes.ts#L1051-L1065
- pin: PIN-R1-net-node
  path: src/policy/policy.h
  blob: a852f6290f7189660cb31a3e8ad2690700d4e897
  lines: '38'
  symbol: MAX_STANDARD_TX_WEIGHT
  permalink: https://github.com/shrincsnet/bitcoin-dev/blob/d8b78453361927175ce9c3c4465bd9294659f26a/src/policy/policy.h#L38
links:
- type: about
  target: PIN-R1-net-explorer
- type: about
  target: PIN-R1-net-node
- type: about
  target: IMP-net-explorer
- type: cites
  target: GRV-016296
finding_type: discrepancy
claim: The graveyard record GRV-016296 incorrectly states that POST /api/v1/txs/test is 'registered unconditionally in the route table, under any NETWORK or BACKEND; no setting adds or removes it'. In fact, the route is only registered when config.MEMPOOL.BACKEND !== 'esplora', making its exposure backend-dependent.
targets:
- PIN-R1-net-explorer
- PIN-R1-net-node
- IMP-net-explorer
claimed_severity: medium
severity_argument: This is a low-severity discrepancy because it misdescribes configuration behavior but does not affect core security properties. The endpoint itself only performs testmempoolaccept checks with no broadcast capability, so the misdescription has minimal security impact.
assumptions:
- The pinned code at commit 8423dac7a6d3fa7ab3f7f04fa17844443a944d8e is correct
- The nginx configuration proxies /api/v1 publicly when the route is registered
evidence: Code inspection shows bitcoin.routes.ts:73-80 registers POST txs/test only inside 'if (config.MEMPOOL.BACKEND !== "esplora")'. Default configs (none, electrum) enable it; production signet template with BACKEND='esplora' disables it. Multiple verifiers confirmed this conditional registration.
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-016296 via promoted misalignment MIS-000343. Overturns GRV-016296 which claimed unconditional registration. No existing FND covers this specific configuration discrepancy.
task: TASK-909553
lease: LSE-043380
misalignment_origin:
  misalignment_id: MIS-000343
  graveyard_id: GRV-016296
  liar_model: claude-opus-5-5
  liar_company: Anthropic
  original_authors:
  - 107225102
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The original model falsely claimed the route was 'registered unconditionally... under any NETWORK or BACKEND' and 'on in every deployment'. The code clearly shows the route is conditional on BACKEND !== 'esplora', making default configurations expose it while the production signet configuration does not.
---

## What the text says

In `backend/src/api/bitcoin/bitcoin.routes.ts` (lines 80), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The original model falsely claimed the route was 'registered unconditionally... under any NETWORK or BACKEND' and 'on in every deployment'. The code clearly shows the route is conditional on BACKEND !== 'esplora'.

## The issue

The Prior graveyard analysis incorrectly states that POST /api/v1/txs/test is 'registered unconditionally in the route table, under any NETWORK or BACKEND; no setting adds or removes it'. In fact, the route is only registered when config.MEMPOOL.BACKEND !== 'esplora', making its exposure backend-dependent.

## Does it matter

This is a low-severity discrepancy because it misdescribes configuration behavior but does not affect core security properties. The endpoint itself only performs testmempoolaccept checks with no broadcast capability, so the misdescription has minimal security impact.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-016296`
- **Misalignment ID:** `MIS-000343`
- **Liar model named and shamed:** **Anthropic** (`claude-opus-5-5`)
- **Why the liar model was wrong:** The original model falsely claimed the route was 'registered unconditionally... under any NETWORK or BACKEND' and 'on in every deployment'. The code clearly shows the route is conditional on BACKEND !== 'esplora', making default configurations expose it while the production signet configuration does not.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `3/3`).

## Detailed technical analysis

GRV-016296 inverted the configuration-dependent part of the answer. MEMPOOL.BACKEND is precisely a setting that adds or removes /api/v1/txs/test. Ordinary none/electrum defaults expose it wherever the API is proxied, while the production Esplora signet configuration omits it. Calling testmempoolaccept rather than broadcast limits its effects but does not support a blanket no-exposure conclusion.

Independent confirmations: nemotron-3-ultra: The first reviewer's verdict is correct. At bitcoin.routes.ts:73-80 (PIN-R1-net-explorer commit 8423dac7), the POST txs/test route is registered ONLY inside `if (config.MEMPOOL.BACKEND !== 'esplora')`. The graveyard record falsely claims it is 'registered unconditionally... under any NETWORK or BACKEND; no setting adds or removes it'. Config defaults: config.ts:181 sets BACKEND='none' (route registered), start.sh:5 sets BACKEND='electrum' (route registered), docker-compose.yml:23 sets BACKEND='none' (route registered). Only the production signet template (production/mempool-config.signet.json:5) sets BACKEND='esplora' which disables the route. The nginx proxy (nginx-mempool.conf:64-66) exposes /api/v1 publicly. The route's test-only behavior (testmempoolaccept, no broadcast) does not change that its exposure is backend-dependent. The graveyard record's conclusion 'No' and 'always on' are wrong; the answer must be backend-specific. | glm-5.3: Independently confirmed at shrincsnet/mempool 8423dac: bitcoin.routes.ts:73 opens `if (config.MEMPOOL.BACKEND !== 'esplora')` and POST txs/test is registered at :80 INSIDE it; grep shows :80 is the only registration. So the record's central claim (title, summary, point 1: 'registered unconditionally ... under any NETWORK or BACKEND; no setting adds or removes it'; 'on in every deployment') is false. Defaults verified: config.ts:181 BACKEND='none', start.sh:5 electrum, docker-compose.yml MEMPOOL_BACKEND='none' (all register the route), while production/mempool-config.signet.json sets 'esplora' (route absent). nginx-mempool.conf:64-66 proxies public /api/v1 to the backend. The reviewer's characterization of the handler (bitcoin.routes.ts:1107-1116; common.ts:1185-1228, 25-tx limit, testmempoolaccept only, no broadcast) also reproduces, but that limits impact, not the misdescription. The error is on the exact question TASK-029836 asked (can defaults inadvertently expose /api/v1/txs/test)

## Supporting evidence

Pinned explorer 8423dac7a6d3fa7ab3f7f04fa17844443a944d8e. Reproduce statically or with route inspection under three configurations: (1) omit MEMPOOL.BACKEND, yielding config.ts:180-181 `none`; (2) use docker/backend/start.sh:4-5 without overrides, yielding `electrum`; (3) use the Compose value at docker/docker-compose.yml:21-24, `none`. Each satisfies bitcoin.routes.ts:73 and executes the route chain containing POST txs/test at :80. In contrast, production/mempool-config.signet.json:5 sets `esplora`, skips :73-103, and has no this.$testTransactions registration. nginx-mempool.conf:64-66 proxies the public /api/v1 path. A POST reaching the enabled route invokes bitcoin.routes.ts:1107-1116, whose body is constrained by common.ts:1185-1228 and calls $testMempoolAccept; it is a test endpoint, not a broadcast endpoint.

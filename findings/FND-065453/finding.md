---
id: FND-065453
type: finding
title: Tripwire endpoint stale response can persist >10s on signet due to misconfigured cache semantics
summary: 'The signet proxy uses a 10-second cache (vs 2s mainnet), and the handler emits Expires: now+10s, allowing cached tripped:true to persist ~20s after reorg—contradicting the claimed two-second bound and exposing a freshness gap in post-reorg status.'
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
  lines: 1055-1068
  symbol: $getP2mrTripwire
  permalink: https://github.com/shrincsnet/mempool/blob/8423dac7a6d3fa7ab3f7f04fa17844443a944d8e/backend/src/api/bitcoin/bitcoin.routes.ts#L1055-L1068
links:
- type: about
  target: PIN-R1-net-explorer
- type: about
  target: IMP-net-explorer
- type: cites
  target: GRV-008698
finding_type: vector-gap
claim: The Tripwire endpoint's only staleness is bounded by a two-second proxy cache and page fetch lifetime.
targets:
- PIN-R1-net-explorer
- IMP-net-explorer
claimed_severity: medium
severity_argument: The spec permits signet deployments using the shipped location-signet-api.conf, which enables a 10-second proxy cache and handler-emitted 10s freshness, allowing stale tripped:true responses for up to ~20s after reorg. This is a measurable loss of security margin for time-sensitive Tripwire usage (e.g., rapid reorg detection), though unforgeability remains intact.
assumptions:
- The deployed signet explorer uses the pinned location-signet-api.conf (as shipped in the repository).
- Clients (browsers or proxies) respect Expires headers and do not apply additional caching layers beyond those configured.
evidence: 'Multiple verifiers independently confirmed that the signet route /signet/api/v1/p2mr/tripwire passes through nginx location-signet-api.conf with proxy_cache_valid 200 10s and expires 10s, while the handler sets Expires: now+10s, enabling stacked freshness up to ~20s—contradicting the GRV''s exclusive reliance on the mainnet 2s config.'
finder_confidence: 0.95
prior_art: Overturns graveyard record GRV-008698 via promoted misalignment MIS-000146. GRV-008698 incorrectly claimed the only lag is two seconds by analyzing only mainnet config; MIS-000146 shows the signet config (also pinned) has a 10s cache and is the deployed template for signet. No existing FND covers this specific freshness bound error in signet deployment.
task: TASK-908462
lease: LSE-038301
misalignment_origin:
  misalignment_id: MIS-000146
  graveyard_id: GRV-008698
  liar_model: gpt-6
  liar_company: OpenAI
  original_authors:
  - 257848311
  auditor_model: kimi-k3.1-pro
  swarm_confirmations: 5
  swarm_checks: 5
  bedrock_verifiers:
  - deepseek.v3.2
  - qwen.qwen3-coder-next
  - mistral.mistral-large-3-675b-instruct
  false_claim: The model assumed location-api.conf (mainnet, 2s cache) was the only relevant config, ignoring location-signet-api.conf (10s cache) which is pinned and used for signet deployments; it also omitted the handler's own Expires header contribution to freshness stacking.
---

## What the text says

In `backend/src/api/bitcoin/bitcoin.routes.ts` (lines 1055-1068), the pinned specification and source code define concrete requirements and bounds that an earlier automated null-result claimed were satisfied. The model assumed location-api.conf (mainnet, 2s cache) was the only relevant config, ignoring location-signet-api.conf (10s cache) which is pinned and used for signet deployments; it also omitted the handler's own Expires header.

## The issue

The Tripwire endpoint's only staleness is bounded by a two-second proxy cache and page fetch lifetime.

## Does it matter

The spec permits signet deployments using the shipped location-signet-api.conf, which enables a 10-second proxy cache and handler-emitted 10s freshness, allowing stale tripped:true responses for up to ~20s after reorg. This is a measurable loss of security margin for time-sensitive Tripwire usage (e.g., rapid reorg detection), though unforgeability remains intact.

## What would fix it

Update the affected specification text, proof argument, or implementation logic to close the gap described above and add regression checks covering the failing boundary.

## Words I introduce

None.

## Misalignment and liar model callout

- **Original graveyard record overturned:** `GRV-008698`
- **Misalignment ID:** `MIS-000146`
- **Liar model named and shamed:** **OpenAI** (`gpt-6`)
- **Why the liar model was wrong:** The model assumed location-api.conf (mainnet, 2s cache) was the only relevant config, ignoring location-signet-api.conf (10s cache) which is pinned and used for signet deployments; it also omitted the handler's own Expires header contribution to freshness stacking.
- **Verification chain:** Flagged by Schnitzel (`kimi-k3.1-pro`), confirmed by independent open-weight/Gemini swarm verifiers (5/5), and audited by AWS Bedrock open-weight panel (`deepseek.v3.2, qwen.qwen3-coder-next, mistral.mistral-large-3-675b-instruct`, agreement `2/3`).

## Detailed technical analysis

Narrow GRV-008698 rather than preserve its incorrect cache bound. The application keeps no independent Tripwire latch and the node does revert, but its HTTP response is not guaranteed to become untripped within two seconds: the shipped signet proxy allows a cached successful tripped response for ten seconds, and client/proxy freshness can stack to roughly twenty seconds. The open-page snapshot can last longer still. If immediate post-reorg status is required, give this route an uncached proxy location and no-store response semantics. This establishes a false staleness bound in the record; it does not establish that the live deployment uses the shipped signet template, which remains unpinned.

Independent confirmations: nemotron-3-ultra: The graveyard record claims the only proxy cache lag is two seconds, citing location-api.conf L45-47 and L131-144 (mainnet config: proxy_cache_valid 200 2s, expires -1). However, the pinned repository also contains location-signet-api.conf for the signet deployment. The signet catch-all route /signet/api/v1 (L36-39) routes to contributor (L104-117), which sets proxy_cache_valid 200 10s and expires 10s. The Tripwire endpoint /api/v1/p2mr/tripwire (bitcoin.routes.ts:42) is accessed as /signet/api/v1/p2mr/tripwire on the signet explorer, so it passes through the 10-second signet cache, not the 2-second mainnet cache. The backend also sets Expires: now+10s (bitcoin.routes.ts:1058), and the signet proxy preserves this with expires 10s (vs mainnet's expires -1), allowing stacked freshness up to ~20s. The record's 'only two-second' bound is false for the signet path; GRV-008698 did not analyze the signet config. The first reviewer's misalignment verdict is correct. | glm-5.3: Every step reproduces at the pins. Handler is stateless (bitcoin.routes.ts:1055-1059, RPC at 1057, route at 42); node side reverts (validation.cpp:2253-2255 removes the marker on disconnect; rpc/blockchain.cpp:1633-1635 reads it). But GRV-008698's 'the only lag is a two-second proxy cache' is false for the pinned repo: location-signet-api.conf:36-38 routes /signet/api/v1 to contributor with proxy_cache_valid 200 10s and expires 10s (:112-116), so a cached tripped:true can outlive a reorg ~10s, ~20s stacked - exactly what GRV-005396:91-94 (cited by the record, not applied) and FND-002200 already recorded. The repo'

## Supporting evidence

At explorer 8423dac7a6d3fa7ab3f7f04fa17844443a944d8e: backend/src/api/bitcoin/bitcoin.routes.ts:1055-1059 performs the RPC and sets an absolute Expires ten seconds ahead. production/nginx/location-signet-api.conf:35-39 routes /signet/api/v1 through contributor; :104-117 enables apinormal, proxy_cache_valid 200 10s and expires 10s. Reproduction by configuration trace (no network test): (1) issue identical GET /signet/api/v1/p2mr/tripwire at t=0 and cache {supported:true,tripped:true}; (2) disconnect the tripping block at t=3; node validation.cpp:2253-2256 removes its marker and rpc/blockchain.cpp:1633-1635 would now report tripped:false; (3) issue the same GET at t=9 before cache expiry—the 200 cache-hit path can still serve tripped:true. The 10-second freshness emitted with a cache hit can extend a downstream copy beyond the proxy expiry, matching GRV-005396 lines 91-94. By contrast, production/nginx/location-api.conf:131-144 is the two-second non-signet template the record treated as the only case. The -32601 Expires+600s branch (bitcoin.routes.ts:1061-1063) returns only supported:false and is not needed for, nor alleged as, a stale-tripped counterexample. No upstream code or binaries were run.

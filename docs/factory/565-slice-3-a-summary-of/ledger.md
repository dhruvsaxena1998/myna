---
v: 1
id: 565
computed: "2026-12-14T10:50:59.755Z"
started: "2026-12-14T08:33:34.000Z"
head: "ee6590832f716a1ee8c60c05e6d4875c3a290baa"
prices: "2026-12-14"
partial: [stage_minutes]
minutes: {"total":137.4,"owner_wait":81.1,"machine":56.3,"unknown":0}
stages: {"spec":{"minutes":11.2,"owner_wait":5.2},"enrich":{"minutes":88,"owner_wait":75.9},"proof":{"minutes":0,"owner_wait":0},"tests":{"minutes":17.8,"owner_wait":0},"build":{"minutes":15.2,"owner_wait":0},"review":{"minutes":0,"owner_wait":0},"pr":{"minutes":5.2,"owner_wait":0}}
owner_wait: {"questions":81.1,"tests":0,"spec-change":0,"high-risk-start":0,"verify":0,"permission":0,"approve":0,"rounds-exhausted":0,"apply":0,"none":0}
tokens: {"total":{"input":534,"output":254462,"cache_read":21804290,"cache_write_5m":1091031,"cache_write_1h":173235,"calls":243},"stages":{"spec":{"input":46,"output":35630,"cache_read":2306162,"cache_write_5m":87815,"cache_write_1h":7967,"calls":22},"enrich":{"input":200,"output":93559,"cache_read":9022546,"cache_write_5m":385338,"cache_write_1h":123671,"calls":91},"proof":{"input":36,"output":8403,"cache_read":718268,"cache_write_5m":35497,"cache_write_1h":4228,"calls":17},"tests":{"input":110,"output":77177,"cache_read":4095900,"cache_write_5m":224597,"cache_write_1h":12046,"calls":50},"build":{"input":76,"output":25760,"cache_read":3193394,"cache_write_5m":227912,"cache_write_1h":5505,"calls":35},"review":{"input":46,"output":10071,"cache_read":1288570,"cache_write_5m":129872,"cache_write_1h":9942,"calls":20},"pr":{"input":20,"output":3862,"cache_read":1179450,"cache_write_5m":0,"cache_write_1h":9876,"calls":8}},"models":{"claude-opus-5-5":{"input":508,"output":247833,"cache_read":21470950,"cache_write_5m":961159,"cache_write_1h":173235,"calls":230},"claude-sonnet-5-5":{"input":26,"output":6629,"cache_read":333340,"cache_write_5m":129872,"cache_write_1h":0,"calls":13}},"subagent_types":{"factory-builder":{"input":66,"output":24646,"cache_read":2675347,"cache_write_5m":227912,"cache_write_1h":0,"calls":31},"factory-enrich":{"input":138,"output":83861,"cache_read":2374813,"cache_write_5m":385338,"cache_write_1h":0,"calls":69},"factory-prover":{"input":28,"output":7443,"cache_read":381046,"cache_write_5m":35497,"cache_write_1h":0,"calls":14},"factory-spec":{"input":36,"output":29139,"cache_read":983928,"cache_write_5m":87815,"cache_write_1h":0,"calls":18},"factory-test-writer":{"input":60,"output":64139,"cache_read":2583014,"cache_write_5m":120680,"cache_write_1h":0,"calls":29},"foreman":{"input":156,"output":28877,"cache_read":12042154,"cache_write_5m":0,"cache_write_1h":173235,"calls":57},"general-purpose":{"input":50,"output":16357,"cache_read":763988,"cache_write_5m":233789,"cache_write_1h":0,"calls":25}}}
cost: {"total":15.8689,"stages":{"spec":1.6768,"enrich":6.5925,"proof":0.5232,"tests":3.5825,"build":2.3378,"review":0.7639,"pr":0.3922},"models":{"claude-opus-5-5":15.4446,"claude-sonnet-5-5":0.4244},"subagent_types":{"factory-builder":2.1678,"factory-enrich":4.0794,"factory-prover":0.4027,"factory-spec":1.2188,"factory-test-writer":2.403,"foreman":4.3725,"general-purpose":1.2247}}
counts: {"spec_review_cycles":4,"build_rounds":1,"blocking_findings":{"1":0},"questions":{"total":25,"owner":12,"spec_review":11,"parent":2,"other":0,"open":0,"superseded":0}}
size: {"files":4,"added":1004,"removed":0}
---

# Ledger

137.4 minutes in total: 81.1 waiting on the owner, 56.3 machine time, 0 unknown. Cost $15.87. Partial: stage minutes.

## Stages

| Stage | Minutes | Owner wait | Tokens in | Tokens out | Cost |
| --- | --- | --- | --- | --- | --- |
| spec | 11.2 (partial) | 5.2 | 2401990 | 35630 | $1.68 |
| enrich | 88 (partial) | 75.9 | 9531755 | 93559 | $6.59 |
| proof | 0 (partial) | 0 | 758029 | 8403 | $0.52 |
| tests | 17.8 (partial) | 0 | 4332653 | 77177 | $3.58 |
| build | 15.2 (partial) | 0 | 3426887 | 25760 | $2.34 |
| review | 0 (partial) | 0 | 1428430 | 10071 | $0.76 |
| pr | 5.2 (partial) | 0 | 1189346 | 3862 | $0.39 |

## Owner wait by reason

| Reason | Minutes |
| --- | --- |
| questions | 81.1 |
| tests | 0 |
| spec-change | 0 |
| high-risk-start | 0 |
| verify | 0 |
| permission | 0 |
| approve | 0 |
| rounds-exhausted | 0 |
| apply | 0 |
| none | 0 |

## Tokens and cost by model

| Model | Input | Output | Cache read | Cache write 5m | Cache write 1h | Calls | Cost |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `claude-opus-5-5` | 508 | 247833 | 21470950 | 961159 | 173235 | 230 | $15.44 |
| `claude-sonnet-5-5` | 26 | 6629 | 333340 | 129872 | 0 | 13 | $0.42 |

## Tokens and cost by subagent type

| Subagent type | Input | Output | Cache read | Cache write 5m | Cache write 1h | Calls | Cost |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `factory-builder` | 66 | 24646 | 2675347 | 227912 | 0 | 31 | $2.17 |
| `factory-enrich` | 138 | 83861 | 2374813 | 385338 | 0 | 69 | $4.08 |
| `factory-prover` | 28 | 7443 | 381046 | 35497 | 0 | 14 | $0.40 |
| `factory-spec` | 36 | 29139 | 983928 | 87815 | 0 | 18 | $1.22 |
| `factory-test-writer` | 60 | 64139 | 2583014 | 120680 | 0 | 29 | $2.40 |
| `foreman` | 156 | 28877 | 12042154 | 0 | 173235 | 57 | $4.37 |
| `general-purpose` | 50 | 16357 | 763988 | 233789 | 0 | 25 | $1.22 |

## Counts

| Count | Value |
| --- | --- |
| Spec review cycles | 4 |
| Build rounds | 1 |
| Blocking findings, round 1 | 0 |
| Questions in total | 25 |
| Questions answered by the owner | 12 |
| Questions answered by the spec review | 11 |
| Questions answered from the parent issue | 2 |
| Questions answered other ways | 0 |
| Questions open | 0 |
| Questions superseded | 0 |

## Size

| Files | Lines added | Lines removed |
| --- | --- | --- |
| 4 | 1004 | 0 |

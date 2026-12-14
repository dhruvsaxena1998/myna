---
v: 1
id: 547
computed: "2026-12-14T08:19:05.818Z"
started: "2026-12-13T10:43:31.000Z"
head: "3579608fe3d49d537450cbad252d095778970f06"
prices: "2026-12-13"
partial: [stage_minutes, owner_wait, machine_minutes, tokens, cost]
minutes: {"total":1295.6,"owner_wait":1075.1,"machine":220.1,"unknown":0.4}
stages: {"spec":{"minutes":246,"owner_wait":231.8},"enrich":{"minutes":911.8,"owner_wait":842.9},"proof":{"minutes":11.7,"owner_wait":0},"tests":{"minutes":89.2,"owner_wait":0},"build":{"minutes":28.1,"owner_wait":0.4},"review":{"minutes":0,"owner_wait":0},"pr":{"minutes":5.7,"owner_wait":0}}
owner_wait: {"questions":1074.7,"tests":0,"spec-change":0,"high-risk-start":0,"verify":0,"permission":0.4,"approve":0,"rounds-exhausted":0,"apply":0,"none":0}
tokens: {"total":{"input":1650,"output":858118,"cache_read":71034028,"cache_write_5m":3505471,"cache_write_1h":971782,"calls":758},"stages":{"spec":{"input":116,"output":100854,"cache_read":4923309,"cache_write_5m":171299,"cache_write_1h":44084,"calls":56},"enrich":{"input":936,"output":440117,"cache_read":31770057,"cache_write_5m":1725565,"cache_write_1h":411794,"calls":434},"proof":{"input":150,"output":45788,"cache_read":3735594,"cache_write_5m":131815,"cache_write_1h":232944,"calls":72},"tests":{"input":180,"output":168326,"cache_read":9262408,"cache_write_5m":1078975,"cache_write_1h":243725,"calls":82},"build":{"input":172,"output":83769,"cache_read":14779923,"cache_write_5m":254569,"cache_write_1h":12550,"calls":71},"review":{"input":72,"output":13492,"cache_read":3710300,"cache_write_5m":143248,"cache_write_1h":14047,"calls":33},"pr":{"input":24,"output":5772,"cache_read":2852437,"cache_write_5m":0,"cache_write_1h":12638,"calls":10}},"models":{"claude-opus-5-5":{"input":1604,"output":850120,"cache_read":70287171,"cache_write_5m":3362223,"cache_write_1h":971782,"calls":736},"claude-sonnet-5-5":{"input":46,"output":7998,"cache_read":746857,"cache_write_5m":143248,"cache_write_1h":0,"calls":22}},"subagent_types":{"factory-builder":{"input":152,"output":81457,"cache_read":12991298,"cache_write_5m":254569,"cache_write_1h":0,"calls":64},"factory-enrich":{"input":704,"output":398810,"cache_read":18538093,"cache_write_5m":1725565,"cache_write_1h":0,"calls":352},"factory-prover":{"input":126,"output":40541,"cache_read":2005238,"cache_write_5m":131815,"cache_write_1h":0,"calls":63},"factory-spec":{"input":82,"output":77931,"cache_read":3556640,"cache_write_5m":171299,"cache_write_1h":0,"calls":41},"factory-test-writer":{"input":118,"output":154153,"cache_read":6214899,"cache_write_5m":948760,"cache_write_1h":0,"calls":56},"foreman":{"input":392,"output":87350,"cache_read":26393642,"cache_write_5m":0,"cache_write_1h":971782,"calls":145},"general-purpose":{"input":76,"output":17876,"cache_read":1334218,"cache_write_5m":273463,"cache_write_1h":0,"calls":37}}}
cost: {"total":56.1645,"stages":{"spec":4.2114,"enrich":27.0823,"proof":4.1861,"tests":12.5644,"build":6.0053,"review":1.3279,"pr":0.7871},"models":{"claude-opus-5-5":55.6516,"claude-sonnet-5-5":0.5129},"subagent_types":{"factory-builder":5.5009,"factory-enrich":20.3145,"factory-prover":1.8714,"factory-spec":3.1268,"factory-test-writer":9.0703,"foreman":14.8016,"general-purpose":1.4791}}
counts: {"spec_review_cycles":20,"build_rounds":1,"blocking_findings":{"1":0},"questions":{"total":61,"owner":29,"spec_review":26,"parent":6,"other":0,"open":0,"superseded":6}}
size: {"files":14,"added":2639,"removed":6}
---

# Ledger

1295.6 minutes in total: 1075.1 (partial) waiting on the owner, 220.1 (partial) machine time, 0.4 unknown. Cost $56.16 (partial). Partial: stage minutes, owner wait, machine time, tokens, cost.

## Stages

| Stage | Minutes | Owner wait | Tokens in | Tokens out | Cost |
| --- | --- | --- | --- | --- | --- |
| spec | 246 (partial) | 231.8 (partial) | 5138808 (partial) | 100854 (partial) | $4.21 (partial) |
| enrich | 911.8 (partial) | 842.9 (partial) | 33908352 (partial) | 440117 (partial) | $27.08 (partial) |
| proof | 11.7 (partial) | 0 (partial) | 4100503 (partial) | 45788 (partial) | $4.19 (partial) |
| tests | 89.2 (partial) | 0 (partial) | 10585288 (partial) | 168326 (partial) | $12.56 (partial) |
| build | 28.1 (partial) | 0.4 (partial) | 15047214 (partial) | 83769 (partial) | $6.01 (partial) |
| review | 0 (partial) | 0 (partial) | 3867667 (partial) | 13492 (partial) | $1.33 (partial) |
| pr | 5.7 (partial) | 0 (partial) | 2865099 (partial) | 5772 (partial) | $0.79 (partial) |

## Owner wait by reason

| Reason | Minutes |
| --- | --- |
| questions | 1074.7 (partial) |
| tests | 0 (partial) |
| spec-change | 0 (partial) |
| high-risk-start | 0 (partial) |
| verify | 0 (partial) |
| permission | 0.4 (partial) |
| approve | 0 (partial) |
| rounds-exhausted | 0 (partial) |
| apply | 0 (partial) |
| none | 0 (partial) |

## Tokens and cost by model

| Model | Input | Output | Cache read | Cache write 5m | Cache write 1h | Calls | Cost |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `claude-opus-5-5` | 1604 (partial) | 850120 (partial) | 70287171 (partial) | 3362223 (partial) | 971782 (partial) | 736 (partial) | $55.65 (partial) |
| `claude-sonnet-5-5` | 46 (partial) | 7998 (partial) | 746857 (partial) | 143248 (partial) | 0 (partial) | 22 (partial) | $0.51 (partial) |

## Tokens and cost by subagent type

| Subagent type | Input | Output | Cache read | Cache write 5m | Cache write 1h | Calls | Cost |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `factory-builder` | 152 (partial) | 81457 (partial) | 12991298 (partial) | 254569 (partial) | 0 (partial) | 64 (partial) | $5.50 (partial) |
| `factory-enrich` | 704 (partial) | 398810 (partial) | 18538093 (partial) | 1725565 (partial) | 0 (partial) | 352 (partial) | $20.31 (partial) |
| `factory-prover` | 126 (partial) | 40541 (partial) | 2005238 (partial) | 131815 (partial) | 0 (partial) | 63 (partial) | $1.87 (partial) |
| `factory-spec` | 82 (partial) | 77931 (partial) | 3556640 (partial) | 171299 (partial) | 0 (partial) | 41 (partial) | $3.13 (partial) |
| `factory-test-writer` | 118 (partial) | 154153 (partial) | 6214899 (partial) | 948760 (partial) | 0 (partial) | 56 (partial) | $9.07 (partial) |
| `foreman` | 392 (partial) | 87350 (partial) | 26393642 (partial) | 0 (partial) | 971782 (partial) | 145 (partial) | $14.80 (partial) |
| `general-purpose` | 76 (partial) | 17876 (partial) | 1334218 (partial) | 273463 (partial) | 0 (partial) | 37 (partial) | $1.48 (partial) |

## Counts

| Count | Value |
| --- | --- |
| Spec review cycles | 20 |
| Build rounds | 1 |
| Blocking findings, round 1 | 0 |
| Questions in total | 61 |
| Questions answered by the owner | 29 |
| Questions answered by the spec review | 26 |
| Questions answered from the parent issue | 6 |
| Questions answered other ways | 0 |
| Questions open | 0 |
| Questions superseded | 6 |

## Size

| Files | Lines added | Lines removed |
| --- | --- | --- |
| 14 | 2639 | 6 |

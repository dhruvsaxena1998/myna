---
v: 1
id: 517
computed: "2026-12-14T15:35:06.664Z"
started: "2026-12-14T12:04:18.000Z"
head: "93db8b69b90f9d063faecb7d200bfeab1307da71"
prices: "2026-12-14"
partial: [stage_minutes, owner_wait, machine_minutes]
minutes: {"total":210.8,"owner_wait":31.6,"machine":178.7,"unknown":0.6}
stages: {"spec":{"minutes":19.1,"owner_wait":5.2},"enrich":{"minutes":62.1,"owner_wait":20.5},"proof":{"minutes":27.5,"owner_wait":0},"tests":{"minutes":56.5,"owner_wait":0.3},"build":{"minutes":29.7,"owner_wait":0},"review":{"minutes":0,"owner_wait":0},"pr":{"minutes":16,"owner_wait":5.6}}
owner_wait: {"questions":17.6,"tests":0.3,"spec-change":0,"high-risk-start":0,"verify":0,"permission":0,"approve":5.6,"rounds-exhausted":0,"apply":0,"none":8}
tokens: {"total":{"input":1330,"output":728454,"cache_read":68712610,"cache_write_5m":2476544,"cache_write_1h":210139,"calls":615},"stages":{"spec":{"input":90,"output":80260,"cache_read":4166303,"cache_write_5m":196559,"cache_write_1h":36884,"calls":42},"enrich":{"input":454,"output":322135,"cache_read":21564018,"cache_write_5m":1248723,"cache_write_1h":79969,"calls":207},"proof":{"input":212,"output":69761,"cache_read":7245302,"cache_write_5m":189584,"cache_write_1h":10033,"calls":104},"tests":{"input":290,"output":178073,"cache_read":19872936,"cache_write_5m":387567,"cache_write_1h":26121,"calls":132},"build":{"input":150,"output":41347,"cache_read":8102953,"cache_write_5m":190253,"cache_write_1h":17750,"calls":71},"review":{"input":98,"output":29255,"cache_read":4030334,"cache_write_5m":263858,"cache_write_1h":19486,"calls":45},"pr":{"input":36,"output":7623,"cache_read":3730764,"cache_write_5m":0,"cache_write_1h":19896,"calls":14}},"models":{"claude-fable-5-2":{"input":324,"output":348653,"cache_read":13346250,"cache_write_5m":1445282,"cache_write_1h":0,"calls":162},"claude-opus-5-5":{"input":660,"output":179752,"cache_read":33807414,"cache_write_5m":453442,"cache_write_1h":210139,"calls":285},"claude-sonnet-5-5":{"input":346,"output":200049,"cache_read":21558946,"cache_write_5m":577820,"cache_write_1h":0,"calls":168}},"subagent_types":{"factory-builder":{"input":124,"output":34093,"cache_read":5727504,"cache_write_5m":190253,"cache_write_1h":0,"calls":61},"factory-enrich":{"input":254,"output":242375,"cache_read":9568328,"cache_write_5m":1088434,"cache_write_1h":0,"calls":127},"factory-prover":{"input":190,"output":65502,"cache_read":5667746,"cache_write_5m":189584,"cache_write_1h":0,"calls":95},"factory-spec":{"input":70,"output":106278,"cache_read":3777922,"cache_write_5m":356848,"cache_write_1h":0,"calls":35},"factory-test-writer":{"input":222,"output":165956,"cache_read":15831442,"cache_write_5m":387567,"cache_write_1h":0,"calls":107},"foreman":{"input":404,"output":91853,"cache_read":26958762,"cache_write_5m":0,"cache_write_1h":210139,"calls":157},"general-purpose":{"input":66,"output":22397,"cache_read":1180906,"cache_write_5m":263858,"cache_write_1h":0,"calls":33}}}
cost: {"total":50.9799,"stages":{"spec":5.9341,"enrich":29.6241,"proof":3.8733,"tests":5.4719,"build":2.1518,"review":2.8667,"pr":1.0579},"models":{"claude-fable-5-2":31.0708,"claude-opus-5-5":14.3075,"claude-sonnet-5-5":5.6016},"subagent_types":{"factory-builder":1.3896,"factory-enrich":22.495,"factory-prover":3.3923,"factory-spec":8.5757,"factory-test-writer":4.2121,"foreman":8.9115,"general-purpose":2.0037}}
counts: {"spec_review_cycles":6,"build_rounds":2,"blocking_findings":{"1":1,"2":0},"questions":{"total":37,"owner":22,"spec_review":15,"parent":0,"other":0,"open":0,"superseded":2}}
size: {"files":13,"added":644,"removed":102}
---

# Ledger

210.8 minutes in total: 31.6 (partial) waiting on the owner, 178.7 (partial) machine time, 0.6 unknown. Cost $50.98. Partial: stage minutes, owner wait, machine time.

## Stages

| Stage | Minutes | Owner wait | Tokens in | Tokens out | Cost |
| --- | --- | --- | --- | --- | --- |
| spec | 19.1 (partial) | 5.2 (partial) | 4399836 | 80260 | $5.93 |
| enrich | 62.1 (partial) | 20.5 (partial) | 22893164 | 322135 | $29.62 |
| proof | 27.5 (partial) | 0 (partial) | 7445131 | 69761 | $3.87 |
| tests | 56.5 (partial) | 0.3 (partial) | 20286914 | 178073 | $5.47 |
| build | 29.7 (partial) | 0 (partial) | 8311106 | 41347 | $2.15 |
| review | 0 (partial) | 0 (partial) | 4313776 | 29255 | $2.87 |
| pr | 16 (partial) | 5.6 (partial) | 3750696 | 7623 | $1.06 |

## Owner wait by reason

| Reason | Minutes |
| --- | --- |
| questions | 17.6 (partial) |
| tests | 0.3 (partial) |
| spec-change | 0 (partial) |
| high-risk-start | 0 (partial) |
| verify | 0 (partial) |
| permission | 0 (partial) |
| approve | 5.6 (partial) |
| rounds-exhausted | 0 (partial) |
| apply | 0 (partial) |
| none | 8 (partial) |

## Tokens and cost by model

| Model | Input | Output | Cache read | Cache write 5m | Cache write 1h | Calls | Cost |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `claude-fable-5-2` | 324 | 348653 | 13346250 | 1445282 | 0 | 162 | $31.07 |
| `claude-opus-5-5` | 660 | 179752 | 33807414 | 453442 | 210139 | 285 | $14.31 |
| `claude-sonnet-5-5` | 346 | 200049 | 21558946 | 577820 | 0 | 168 | $5.60 |

## Tokens and cost by subagent type

| Subagent type | Input | Output | Cache read | Cache write 5m | Cache write 1h | Calls | Cost |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `factory-builder` | 124 | 34093 | 5727504 | 190253 | 0 | 61 | $1.39 |
| `factory-enrich` | 254 | 242375 | 9568328 | 1088434 | 0 | 127 | $22.50 |
| `factory-prover` | 190 | 65502 | 5667746 | 189584 | 0 | 95 | $3.39 |
| `factory-spec` | 70 | 106278 | 3777922 | 356848 | 0 | 35 | $8.58 |
| `factory-test-writer` | 222 | 165956 | 15831442 | 387567 | 0 | 107 | $4.21 |
| `foreman` | 404 | 91853 | 26958762 | 0 | 210139 | 157 | $8.91 |
| `general-purpose` | 66 | 22397 | 1180906 | 263858 | 0 | 33 | $2.00 |

## Counts

| Count | Value |
| --- | --- |
| Spec review cycles | 6 |
| Build rounds | 2 |
| Blocking findings, round 1 | 1 |
| Blocking findings, round 2 | 0 |
| Questions in total | 37 |
| Questions answered by the owner | 22 |
| Questions answered by the spec review | 15 |
| Questions answered from the parent issue | 0 |
| Questions answered other ways | 0 |
| Questions open | 0 |
| Questions superseded | 2 |

## Size

| Files | Lines added | Lines removed |
| --- | --- | --- |
| 13 | 644 | 102 |

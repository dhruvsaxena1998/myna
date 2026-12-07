# What Myna costs a user next to Wispr Flow and Granola

Prices checked on 2026-12-06. Open [report.html](report.html) in a browser for the calculator, the cost chart and the side-by-side table.

## Findings

- ElevenLabs Scribe v2 costs $0.20 per audio hour direct and about $0.22 through OpenRouter (`elevenlabs/scribe-v2`). ([ElevenLabs](https://elevenlabs.io/pricing/api), [OpenRouter](https://openrouter.ai/elevenlabs/scribe-v2))
- Every ElevenLabs plan works out to $0.20 per hour, so a plan is prepaid credit, not a discount. The Free plan includes about 4.5 hours of Scribe a month.
- Wispr Flow Pro is $15 a month, or $12 billed yearly. Granola Business is $14, and Granola Basic is free with 30 days of history. Both now do dictation and meeting notes. ([Wispr Flow](https://wisprflow.ai/pricing), [Granola](https://www.granola.ai/pricing))
- In India, Wispr Flow Pro is ₹320 a month (about $3.60) and Teams ₹693 a seat (about $7.90), checked by hand on 2026-12-07. At that price Wispr costs less than Myna + Scribe past about 18 cloud hours a month, so for Indian users the case for Myna is local-first privacy and Hinglish, not cost.
- $12 to $15 a month buys 60 to 75 hours of Scribe audio.
- With 8 meeting hours a week sent to Scribe and dictation kept local, Myna costs a user about $6 a month through OpenRouter today, and about $4 with a direct ElevenLabs adapter and its free hours. Sending a third of meetings to the cloud brings it under $1.
- Summaries cost nothing extra when they run on a local model or on the user's Claude Code or Codex subscription.

## Not checked

- Whether OpenRouter's Scribe reply has the `segments` Myna's Endpoint needs.
- Any fee OpenRouter adds when you buy credit.
- Which ElevenLabs plan gets which hours: the pricing page lists hours without plan names.
- Wispr Flow's and Granola's Hinglish quality.

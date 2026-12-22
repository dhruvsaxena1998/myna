<!-- The Meeting notes page (docs/settings.html, VIEWS.meetings): the switch and its shortcut, the Summary and transcript cleanup, the muted-voice switch, the browser add-on, models and permissions. -->
<script lang="ts" module>
  /** `key` is an accelerator, or "" for no shortcut. */
  export type Notes = { on: boolean; key: string; keep_teams: boolean; keep_meet: boolean; offer_calls: boolean; stop_on_end: boolean; show_pill: boolean; ask_write_up: boolean; video?: boolean };
</script>

<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import type { Snippet } from "svelte";
  import BrowserAddon from "$lib/BrowserAddon.svelte";
  import MarkdownFolder from "$lib/MarkdownFolder.svelte";
  import Permissions, { type Perms } from "$lib/Permissions.svelte";
  import ShortcutButton from "$lib/ShortcutButton.svelte";
  import { PRESS, Recorder } from "$lib/recorder.svelte";

  // `connected` and `code` are the add-on's, kept by the page so they stay current while away.
  // `models`: the Models group, which needs the page's model state. `summaryRows`: the Summary and Transcript cleanup groups, held by the page for their drill-ins.
  let { notes = $bindable(), perms, connected = $bindable(), code = $bindable(), loadError, models, summaryRows }:
    { notes: Notes; perms: Perms; connected: boolean; code: string; loadError: string; models: Snippet; summaryRows: Snippet } = $props();
  let keepError = $state("");

  const rec = new Recorder<"notes">({
    fn: false,
    mods: false,
    save: (_, key) => save({ ...notes, key }, false, true),
  });

  /** `keep`: the muted-voice switch, whose error shows under its own group. `wait`: a recorder's pick, shown once the save works. */
  async function save(next: Notes, keep = false, wait = false) {
    const was = notes;
    if (!wait) notes = next;
    if (keep) keepError = "";
    else rec.error = "";
    try {
      await invoke("meeting_set", { notes: next });
      notes = next;
    } catch (err) {
      notes = was;
      if (keep) keepError = String(err);
      else rec.error = String(err);
    }
  }
  // Asked for here, so macOS's pop-up never comes in the middle of a call.
  async function video(on: boolean) {
    await save({ ...notes, video: on });
    if (on && notes.video && !perms.screen) await invoke("permission_ask", { kind: "screen" }).catch(() => {}); // the Permissions row shows it's still off
  }
  const recording = $derived(rec.recording === "notes");
  const keysDesc = $derived(recording ? PRESS : "Works from any app, even when the window is closed.");
  const keepDesc = $derived(connected ? "Myna sees your mute button through the browser add-on." : "Needs the browser add-on. Connect it below.");
  const KEEP = [["keep_teams", "Microsoft Teams on the web"], ["keep_meet", "Google Meet"]] as const;
</script>

<svelte:window onkeydown={rec.onkeydown} onkeyup={rec.onkeyup} onblur={() => rec.record(null)} />

<section aria-labelledby="meet-h">
  <h2 id="meet-h" class="sr-only">Meeting notes</h2>
  <ul class="list">
    <li class="row">
      <span><label class="name" for="meet-on">Use meeting notes</label><span class="desc">Record your calls and get notes, a summary and answers to your questions.</span></span>
      <input id="meet-on" type="checkbox" role="switch" class="switch" checked={notes.on} onchange={(e) => save({ ...notes, on: e.currentTarget.checked })} />
    </li>
    {#if notes.on}
      <li class="row wide">
        <span><span class="name">Recording shortcut</span><span class="desc" title={keysDesc}>{keysDesc}</span></span>
        <span class="end">
          <ShortcutButton id="rec-notes" name="Recording shortcut" key={notes.key} {recording} onclick={() => rec.record(recording ? null : "notes")} />
          <!-- Its place stays when there's no key, so removing it moves nothing. -->
          <button class="btn quiet icon" title="Remove" aria-label="Remove the Recording shortcut" style:visibility={notes.key ? null : "hidden"} onclick={() => save({ ...notes, key: "" })}>
            <svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M7 7l10 10M17 7L7 17" /></svg>
          </button>
        </span>
      </li>
      <li class="row">
        <span><label class="name" for="offer-calls">Offer to record calls</label><span class="desc">When Slack, Teams, Gather or a browser holds your mic for a call, Myna offers to start notes. It never starts on its own. Slack clips and Teams voice messages may be offered too.</span></span>
        <input id="offer-calls" type="checkbox" role="switch" class="switch" checked={notes.offer_calls} onchange={(e) => save({ ...notes, offer_calls: e.currentTarget.checked })} />
      </li>
      <li class="row">
        <span><label class="name" for="stop-on-end">Stop when the call ends</label><span class="desc">When the call's app lets go of your mic, Myna stops recording at once and asks: Keep recording turns your mic back on, and with no answer in 30 seconds the meeting ends. If you're in a call again by then, it asks whether that's the same meeting. Off, recording goes on with only your mic, and a new call offers a new recording. If an app lets go of the mic while you’re muted, 10 minutes muted counts as the end. An app that keeps the mic open between calls, such as Arc or Zoom, hides the end.</span></span>
        <input id="stop-on-end" type="checkbox" role="switch" class="switch" checked={notes.stop_on_end} onchange={(e) => save({ ...notes, stop_on_end: e.currentTarget.checked })} />
      </li>
      <li class="row">
        <span><label class="name" for="show-pill">Show the recording pill</label><span class="desc">Off, nothing floats on screen while recording; the menu bar still shows the time, Pause and Stop. Call offers, the end countdown and the choice of Local or Endpoint after each meeting still show.</span></span>
        <input id="show-pill" type="checkbox" role="switch" class="switch" checked={notes.show_pill} onchange={(e) => save({ ...notes, show_pill: e.currentTarget.checked })} />
      </li>
      <li class="row">
        <span><label class="name" for="ask-write-up">Ask before writing up</label><span class="desc">When a meeting stops, the pill waits 10 seconds with Skip, so you can keep the recording without writing it up. Write it up later from the meeting. Off, it’s written up at once unless you’ve saved an Endpoint.</span></span>
        <input id="ask-write-up" type="checkbox" role="switch" class="switch" checked={notes.ask_write_up} onchange={(e) => save({ ...notes, ask_write_up: e.currentTarget.checked })} />
      </li>
      <li class="row">
        <span><label class="name" for="video">Record the call’s window</label><span class="desc">Saves a video of the call app’s window with the meeting, on this Mac only. If the app has several windows, Myna asks which one. The picture stands still while that window is minimised or fully covered. Up to about 450 MB an hour. Needs Screen Recording.</span></span>
        <input id="video" type="checkbox" role="switch" class="switch" checked={notes.video ?? false} onchange={(e) => video(e.currentTarget.checked)} />
      </li>
    {/if}
  </ul>
  <p class="err" role="status">{rec.error}</p>
</section>

{#if notes.on}
  {@render summaryRows()}
  <section aria-labelledby="keep-h">
    <h2 id="keep-h">Keep my voice when muted</h2>
    <p class="help">What you say while muted is left out of the notes, unless you turn on the app here.</p>
    <ul class="list">
      {#each KEEP as [key, app] (key)}
        <li class="row">
          <span><label class="name" for={key}>{app}</label><span class="desc" title={keepDesc}>{keepDesc}</span></span>
          <input id={key} type="checkbox" role="switch" class="switch" aria-label="Keep my voice when muted in {app}" disabled={!connected}
            checked={notes[key] && connected} onchange={(e) => save({ ...notes, [key]: e.currentTarget.checked }, true)} />
        </li>
      {/each}
    </ul>
    <p class="err" role="status">{keepError}</p>
  </section>
  <MarkdownFolder />
  <BrowserAddon bind:connected bind:code {loadError} />
  {@render models()}
  <section aria-labelledby="perm-h">
    <h2 id="perm-h">Permissions</h2>
    <ul class="list"><Permissions initial={perms} kinds={["mic", "audio", ...(notes.video ? (["screen"] as const) : []), ...(notes.key ? (["ax", "input"] as const) : [])]} rows shortcut /></ul>
  </section>
{/if}

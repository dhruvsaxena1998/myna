<!-- What macOS lets Myna use (prototype: obPerms rows): voice typing's, or meeting notes'. Onboarding (story 02) reuses this. -->
<script lang="ts" module>
  /** `audio` is "unknown" when macOS gives no way to check; it asks the first time a meeting records. */
  /** `screen`: Screen Recording, for a meeting's window video. */
  /** `input`: Input Monitoring, so the event tap hears shortcuts with a key (#505). */
  export type Perms = { mic: "ask" | "allowed" | "denied"; ax: boolean; audio: "ask" | "allowed" | "denied" | "unknown"; input?: boolean; screen?: boolean };
  type Kind = "mic" | "ax" | "audio" | "input" | "screen";
</script>

<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount } from "svelte";

  // `rows`: just the `<li>` rows, for a list that already exists (Listen's, under Use voice typing).
  // Bind `initial` to keep what was granted when this unmounts (setup's Back and Continue).
  // `shortcut`: the page sets a shortcut (Listen, Meeting notes), so Accessibility is there to hear it, and a missing
  // Input Monitoring gets Hex's warning (#505, Q38, Q40).
  let { initial = $bindable(), kinds = ["mic", "ax"], rows: bare = false, shortcut = false }: { initial: Perms; kinds?: Kind[]; rows?: boolean; shortcut?: boolean } = $props();

  let perms = $derived(initial); // assignable: refreshed on mount, on focus and after asking
  const refresh = async () => (perms = initial = await invoke<Perms>("permissions_state"));
  // Back from System Settings with Accessibility still off: the stale-entry hint shows, and only then.
  let opened = $state(false), back = $state(false);
  // The user switches things on in System Settings, then comes back.
  onMount(() => {
    refresh(); // the page loaded its copy when the window opened; something may be allowed since
    const off = getCurrentWindow().onFocusChanged(({ payload }) => {
      if (!payload) return;
      if (opened) back = true;
      refresh();
    });
    return () => void off.then((f) => f());
  });

  async function ask(kind: Kind) {
    if (kind === "ax") opened = true;
    await invoke("permission_ask", { kind });
    await refresh();
  }

  const ON = "Switch Myna on in System Settings, then come back.";
  const items = $derived(
    [
      { kind: "mic" as const, title: "Microphone", desc: "So Myna can hear you.", ok: perms.mic === "allowed", popup: perms.mic === "ask" },
      { kind: "ax" as const, title: "Accessibility", desc: !perms.ax ? ON : shortcut ? "So Myna can hear your shortcut." : "So Myna can put your words into your app.", ok: perms.ax, popup: false },
      { kind: "input" as const, title: "Input Monitoring", desc: perms.input ? "So Myna can hear a shortcut that has a key in it." : ON, ok: !!perms.input, popup: false },
      { kind: "audio" as const, title: "Screen & System Audio Recording", desc: perms.audio === "unknown" ? "Myna can’t check this one. Your Mac asks the first time you record a meeting." : "So Myna can hear the other people on a call.", ok: perms.audio === "allowed", popup: perms.audio === "ask" },
      { kind: "screen" as const, title: "Screen Recording", desc: perms.screen ? "So Myna can record the call’s window." : "Switch Myna on in System Settings, then quit and reopen Myna.", ok: !!perms.screen, popup: false },
    ].filter((r) => kinds.includes(r.kind)),
  );
</script>

{#snippet list()}
  {#each items as r (r.kind)}
    <li class="row">
      <span><span class="name">{r.title}</span><span class="desc" title={r.desc}>{r.desc}</span>{#if r.kind === "ax" && back && !r.ok}<span class="desc">Still asking? Remove Myna from the list with −, then open System Settings again.</span>{/if}</span>
      <!-- Fixed width so Allowed and the buttons swap without moving the text. -->
      <span class="state">
        {#if r.ok}
          <span class="ok"><svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>Allowed</span>
        {:else if r.kind === "input" && shortcut}
          <!-- As Hex: the warning under this row has the one button (Q41). -->
        {:else if r.popup}
          <button class="btn" aria-label="Allow {r.title}" onclick={() => ask(r.kind)}>Allow</button>
        {:else}
          <button class="btn" aria-label="Open System Settings for {r.title}" onclick={() => ask(r.kind)}>Open System Settings</button>
        {/if}
      </span>
    </li>
    {#if r.kind === "input" && !r.ok && shortcut}
      <!-- Hex's warning: without it a key with no modifier, or meeting notes' key, sends Myna nothing to hint from. -->
      <!-- `wide`: a narrow page puts the button under the text (trial 3 C231). -->
      <li class="row wide">
        <span class="warn"><svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 4l9 16H3zM12 10v4M12 17h.01" /></svg>Input Monitoring is required so Myna can hear your shortcut.</span>
        <button class="btn" onclick={() => ask("input")}>Open Input Monitoring Settings</button>
      </li>
    {/if}
  {/each}
{/snippet}

{#if bare}
  {@render list()}
{:else}
  <section aria-labelledby="perm-h">
    <h2 id="perm-h">Permissions</h2>
    <p class="help">Your Mac asks once for each.{#if kinds.includes("ax")} For Accessibility, switch Myna on in System Settings, then come back.{/if}</p>
    <ul class="list">{@render list()}</ul>
  </section>
{/if}

<style>
  .warn { display: flex; align-items: center; gap: var(--sp-2); font-weight: var(--fw-medium); }
  .warn .ic { color: var(--caution); }
  .state { display: flex; justify-content: flex-end; align-items: center; min-width: 164px; height: var(--h-ctl); }
  /* Narrow: the description gets the room (docs/settings.html). */
  @container (max-width: 480px) { .state { min-width: 0; } }
</style>

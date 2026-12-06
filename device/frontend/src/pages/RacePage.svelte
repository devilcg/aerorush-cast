<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { api, message } from "@/api/client";
  import type { Settings } from "@/types/settings";
  import type { RaceStatus } from "@/types/race";
  import { settings } from "@/stores/settings.svelte";
  import { snackbar } from "@/stores/snackbar.svelte";
  import Card from "@/components/ui/Card.svelte";
  import Field from "@/components/ui/Field.svelte";
  import Switch from "@/components/ui/Switch.svelte";
  import Select from "@/components/ui/Select.svelte";
  import TextField from "@/components/ui/TextField.svelte";
  import { btn } from "@/components/ui/buttons";
  import Play from "@lucide/svelte/icons/play";
  import Square from "@lucide/svelte/icons/square";
  import RotateCcw from "@lucide/svelte/icons/rotate-ccw";
  import Rewind from "@lucide/svelte/icons/rewind";
  import Save from "@lucide/svelte/icons/save";
  import ExternalLink from "@lucide/svelte/icons/external-link";

  let { race = $bindable(), tab }: { race: Settings["race"]; tab: string } =
    $props();

  let status = $state<RaceStatus | null>(null);
  let pilot = $state("");
  let busy = $state(false);
  let timer: ReturnType<typeof setInterval> | null = null;

  async function refresh() {
    try {
      status = await api.race();
    } catch {
      // Tried again shortly
    }
  }

  onMount(() => {
    pilot = settings.saved?.race.pilot ?? "";
    refresh();
    timer = setInterval(refresh, 500);
  });
  onDestroy(() => {
    if (timer) clearInterval(timer);
  });

  async function act(fn: () => Promise<unknown>, done?: string) {
    busy = true;
    try {
      await fn();
      if (done) snackbar.show(done);
      await refresh();
    } catch (e) {
      snackbar.show(message(e));
    } finally {
      busy = false;
    }
  }

  async function setPilot() {
    await act(async () => {
      status = await api.racePilot(pilot);
      await settings.refresh("race");
    }, "Pilot set");
  }

  const timerLinked = $derived(
    race.rotorhazard.enabled && !!status?.timer.connected,
  );

  const SEATS = Array.from({ length: 8 }, (_, i) => ({
    label: `Seat ${i + 1}`,
    value: i + 1,
  }));
  const SIZES = [3, 4, 5, 6, 8, 10].map((v) => ({
    label: `${v}%`,
    value: v,
  }));
  const REPLAY = [10, 15, 20, 30, 45, 60].map((v) => ({
    label: `${v} s`,
    value: v,
  }));

  function setBox(i: number, value: string) {
    const list = [...race.multiview];
    while (list.length <= i) list.push("");
    list[i] = value.trim();
    race.multiview = list.filter((a, j) => a !== "" || j < i);
    while (race.multiview.length && race.multiview.at(-1) === "")
      race.multiview.pop();
  }

  const boxes = $derived(
    (settings.saved?.race.multiview ?? []).filter((a) => a.trim()),
  );
</script>

<div class="flex flex-col gap-4">
  {#if tab === "live" || tab === ""}
    <Card
      title="Pilot"
      description="Shown on the video and used in recording names."
    >
      <Field label="Who's flying" for="race-pilot">
        <TextField
          id="race-pilot"
          bind:value={pilot}
          maxlength={32}
          placeholder="Name"
          onkeydown={(e) => {
            if (e.key === "Enter") setPilot();
          }}
        />
        <button
          type="button"
          class={btn.primary}
          disabled={busy}
          onclick={setPilot}
        >
          Use name
        </button>
      </Field>
      {#if status && status.pilot && status.pilot !== pilot.trim()}
        <p class="px-4 py-3 text-[12px] text-muted">
          From the timer's heat: <span class="text-fg">{status.pilot}</span>
        </p>
      {/if}
    </Card>

    <Card
      title="Race clock"
      description={timerLinked
        ? "Following the RotorHazard timer."
        : "A stopwatch you start and stop here."}
    >
      <div class="flex flex-col items-center gap-3 px-4 py-5">
        <span
          class="font-mono text-5xl font-semibold text-fg tabular-nums"
          data-no-i18n>{status?.lines.clock || "0:00.0"}</span
        >
        {#if status?.lines.laps}
          <span class="font-mono text-[15px] text-muted" data-no-i18n
            >{status.lines.laps}</span
          >
        {/if}
        {#if timerLinked && status}
          <span class="text-[12px] text-muted">
            {#if status.heat.status === "racing"}Racing
            {:else if status.heat.status === "staging"}Staging
            {:else if status.heat.status === "done"}Race over
            {:else}Ready{/if}
          </span>
        {:else}
          <div class="flex gap-2">
            {#if status?.stopwatch_running}
              <button
                type="button"
                class={btn.plain}
                disabled={busy}
                onclick={() => act(() => api.raceTimer("stop"))}
              >
                <Square class="h-3.5 w-3.5" aria-hidden="true" /> Stop
              </button>
            {:else}
              <button
                type="button"
                class={btn.primary}
                disabled={busy}
                onclick={() => act(() => api.raceTimer("start"))}
              >
                <Play class="h-3.5 w-3.5" aria-hidden="true" /> Start
              </button>
            {/if}
            <button
              type="button"
              class={btn.plain}
              disabled={busy}
              onclick={() => act(() => api.raceTimer("reset"))}
            >
              <RotateCcw class="h-3.5 w-3.5" aria-hidden="true" /> Reset
            </button>
          </div>
        {/if}
        {#if race.rotorhazard.enabled && status && !status.timer.connected}
          <p class="text-[12px] text-down">
            Not connected to RotorHazard{status.timer.error
              ? `: ${status.timer.error}`
              : ""}
          </p>
        {/if}
      </div>
    </Card>

    <Card
      title="Instant replay"
      description="The last seconds of video, kept in memory."
    >
      <Field
        label="Show again"
        help="Plays on HDMI, the browsers and the streams, then goes back to live."
      >
        <span class="text-[12px] text-muted tabular-nums"
          >{Math.floor(status?.replay.seconds ?? 0)} s</span
        >
        <button
          type="button"
          class={btn.primary}
          disabled={busy || !status?.replay.seconds || status?.replay.playing}
          onclick={() => act(() => api.replayPlay())}
        >
          <Rewind class="h-3.5 w-3.5" aria-hidden="true" />
          {status?.replay.playing ? "Replaying…" : "Replay"}
        </button>
      </Field>
      <Field
        label="Save as a clip"
        help="Into the recordings folder, with a QR code to download it."
      >
        <button
          type="button"
          class={btn.plain}
          disabled={busy || !status?.replay.seconds}
          onclick={() => act(() => api.replaySave(), "Clip saved")}
        >
          <Save class="h-3.5 w-3.5" aria-hidden="true" /> Save clip
        </button>
      </Field>
      {#if status?.replay.error}
        <p class="px-4 py-3 text-[12px] text-down">{status.replay.error}</p>
      {/if}
    </Card>

    <Card
      title="Download"
      description="After each recording, a QR code shows on HDMI for 45 seconds. Phones on the same network can scan it."
    >
      {#if status?.download}
        <div
          class="flex flex-col items-center gap-3 px-4 py-4 sm:flex-row sm:items-start"
        >
          {#if status.download.url}
            <img
              src={api.downloadQrUrl(status.download.token)}
              alt="QR code"
              class="h-40 w-40 rounded-md border border-line bg-white p-1"
            />
          {/if}
          <div class="min-w-0 text-[13px]">
            <p class="break-all text-fg" data-no-i18n>{status.download.name}</p>
            {#if status.download.url}
              <a
                href={status.download.url}
                target="_blank"
                rel="noreferrer"
                class="mt-1 inline-flex items-center gap-1 break-all text-primary"
                data-no-i18n
                >{status.download.url}<ExternalLink class="h-3 w-3" /></a
              >
              <p class="mt-1 text-[12px] text-muted">
                The link works for an hour.
              </p>
            {:else}
              <p class="mt-1 text-[12px] text-down">
                The box has no network address yet.
              </p>
            {/if}
          </div>
        </div>
      {:else}
        <p class="px-4 py-3 text-[12px] text-muted">Nothing recorded yet.</p>
      {/if}
    </Card>
  {:else if tab === "settings"}
    <Card
      title="Text on the video"
      description="Drawn into the picture itself, so HDMI, browsers, streams and recordings all have it."
    >
      <Field
        label="Draw text"
        for="race-overlay"
        help="Takes a decode and an encode on the Pi and adds a little delay. Not for USB cameras."
      >
        <Switch id="race-overlay" bind:checked={race.overlay} />
      </Field>
      <Field
        label="Pilot's name"
        for="race-show-pilot"
        disabled={!race.overlay}
      >
        <Switch
          id="race-show-pilot"
          bind:checked={race.show_pilot}
          disabled={!race.overlay}
        />
      </Field>
      <Field label="Race clock" for="race-show-clock" disabled={!race.overlay}>
        <Switch
          id="race-show-clock"
          bind:checked={race.show_clock}
          disabled={!race.overlay}
        />
      </Field>
      <Field
        label="Laps"
        for="race-show-laps"
        help="From RotorHazard."
        disabled={!race.overlay}
      >
        <Switch
          id="race-show-laps"
          bind:checked={race.show_laps}
          disabled={!race.overlay}
        />
      </Field>
      <Field label="Text size" for="race-size" disabled={!race.overlay}>
        <Select
          id="race-size"
          bind:value={race.text_percent}
          options={SIZES}
          disabled={!race.overlay}
        />
      </Field>
      {#if race.overlay && status && !status.font}
        <p class="px-4 py-3 text-[12px] text-down">
          No font for the text on this device. Install fonts-nanum.
        </p>
      {/if}
    </Card>

    <Card
      title="RotorHazard"
      description="Laps and the race clock from a RotorHazard timer on the network."
    >
      <Field label="Connect" for="rh-enabled">
        <Switch id="rh-enabled" bind:checked={race.rotorhazard.enabled} />
      </Field>
      <Field
        label="Timer address"
        for="rh-address"
        help="e.g. 192.168.4.20 or rotorhazard.local:5000"
        disabled={!race.rotorhazard.enabled}
      >
        <TextField
          id="rh-address"
          bind:value={race.rotorhazard.address}
          mono
          placeholder="192.168.4.20"
          disabled={!race.rotorhazard.enabled}
        />
      </Field>
      <Field
        label="Seat"
        for="rh-seat"
        help="The node this box's pilot flies on."
        disabled={!race.rotorhazard.enabled}
      >
        <Select
          id="rh-seat"
          bind:value={race.rotorhazard.seat}
          options={SEATS}
          disabled={!race.rotorhazard.enabled}
        />
      </Field>
      <Field
        label="Pilot from the heat"
        for="rh-heat-pilot"
        help="Uses the callsign in the current heat instead of the name typed in."
        disabled={!race.rotorhazard.enabled}
      >
        <Switch
          id="rh-heat-pilot"
          bind:checked={race.rotorhazard.use_heat_pilot}
          disabled={!race.rotorhazard.enabled}
        />
      </Field>
      <Field
        label="Record each race"
        for="rh-auto-record"
        help="Starts when the race stages, stops 5 seconds after it ends. A QR code shows on HDMI after each."
        disabled={!race.rotorhazard.enabled}
      >
        <Switch
          id="rh-auto-record"
          bind:checked={race.rotorhazard.auto_record}
          disabled={!race.rotorhazard.enabled}
        />
      </Field>
      <Field
        label="Best lap clips"
        for="rh-best-lap"
        help="Saves this seat's best lap of each heat into the recordings folder. Laps longer than the replay length are cut short."
        disabled={!race.rotorhazard.enabled}
      >
        <Switch
          id="rh-best-lap"
          bind:checked={race.rotorhazard.best_lap_clips}
          disabled={!race.rotorhazard.enabled}
        />
      </Field>
    </Card>

    <Card title="Instant replay">
      <Field
        label="Keep"
        for="race-replay"
        help="Kept in memory; longer takes more of it."
      >
        <Select
          id="race-replay"
          bind:value={race.replay_seconds}
          options={REPLAY}
        />
      </Field>
    </Card>

    <Card
      title="Multiview"
      description="Other boxes to show side by side on the Multiview tab."
    >
      {#each [0, 1, 2, 3] as i (i)}
        <Field label={`Box ${i + 1}`} for={`mv-${i}`}>
          <TextField
            id={`mv-${i}`}
            value={race.multiview[i] ?? ""}
            mono
            placeholder="aerorush-cast-2.local"
            oninput={(e) => setBox(i, (e.target as HTMLInputElement).value)}
          />
        </Field>
      {/each}
    </Card>
  {:else if tab === "multiview"}
    {#if boxes.length}
      <div class="grid gap-2 {boxes.length > 1 ? 'sm:grid-cols-2' : ''}">
        {#each boxes as box (box)}
          <div class="overflow-hidden rounded-xl border border-line bg-black">
            <div
              class="flex items-center justify-between bg-surface px-3 py-1.5 text-[12px]"
            >
              <span class="font-mono text-fg" data-no-i18n>{box}</span>
              <a
                href={`http://${box}/`}
                target="_blank"
                rel="noreferrer"
                class="inline-flex items-center gap-1 text-primary"
              >
                Open <ExternalLink class="h-3 w-3" />
              </a>
            </div>
            <iframe
              src={`http://${box}/?kiosk`}
              title={box}
              class="aspect-video w-full border-0"
              allow="autoplay; fullscreen"
            ></iframe>
          </div>
        {/each}
      </div>
      <p class="text-[12px] text-muted">
        Each box needs viewing without a password, or a login in its own tab
        first.
      </p>
    {:else}
      <p class="text-[13px] text-muted">
        Add the other boxes' addresses on the Settings tab.
      </p>
    {/if}
  {/if}
</div>

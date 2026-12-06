<script lang="ts">
  import { onDestroy } from "svelte";
  import { api, message } from "@/api/client";
  import { snackbar } from "@/stores/snackbar.svelte";
  import Card from "@/components/ui/Card.svelte";
  import Field from "@/components/ui/Field.svelte";
  import { btn } from "@/components/ui/buttons";

  type Status = {
    active: boolean;
    frames: number;
    seconds: number;
    dropped: number;
  };

  const MARKS = ["Ground", "Hover", "Climb", "Descend", "Full speed", "Land"];

  let status = $state<Status | null>(null);
  let custom = $state("");
  let timer: ReturnType<typeof setInterval> | null = null;

  async function refresh() {
    try {
      status = await api.captureStatus();
    } catch {
      // shown on the next try
    }
  }

  $effect(() => {
    refresh();
    timer = setInterval(refresh, 1000);
    return () => {
      if (timer) clearInterval(timer);
    };
  });
  onDestroy(() => {
    if (timer) clearInterval(timer);
  });

  async function run(fn: () => Promise<unknown>) {
    try {
      await fn();
      await refresh();
    } catch (e) {
      snackbar.show(message(e));
    }
  }

  async function mark(label: string) {
    if (!label.trim()) return;
    await run(() => api.captureMark(label.trim()));
    snackbar.show(`Marked: ${label}`);
  }
</script>

<Card
  title="Telemetry capture"
  description="Records every DUML frame with the time, for working out where altitude and speed are. Fly something known, mark it, then compare the frames on a computer."
>
  <Field
    label={status?.active ? "Capturing" : "Capture"}
    help={status?.active
      ? `${status.frames} frames, ${status.seconds} s${status.dropped ? `, ${status.dropped} dropped` : ""}`
      : "Kept in memory until downloaded."}
  >
    {#if status?.active}
      <a class={btn.primary} href={api.captureUrl(true)} download
        >Stop and download</a
      >
    {:else}
      <button
        type="button"
        class={btn.primary}
        onclick={() => run(() => api.captureStart())}>Start</button
      >
    {/if}
  </Field>
  {#if status?.active}
    <div class="flex flex-wrap gap-2 px-4 py-3">
      {#each MARKS as m (m)}
        <button type="button" class={btn.plain} onclick={() => mark(m)}
          >{m}</button
        >
      {/each}
      <input
        bind:value={custom}
        placeholder="Note"
        maxlength="64"
        class="w-40 rounded-md border border-line bg-surface-2 px-2 py-1.5 text-[13px] text-fg outline-none focus:border-primary"
        onkeydown={(e) => {
          if (e.key === "Enter") {
            mark(custom);
            custom = "";
          }
        }}
      />
    </div>
  {/if}
</Card>

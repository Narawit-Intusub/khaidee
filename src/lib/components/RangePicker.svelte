<script lang="ts">
  import { isoDay } from "../format";

  let { from = $bindable(), to = $bindable() }: { from: string; to: string } = $props();

  const today = isoDay();
  const presets = [
    { label: "วันนี้", from: today, to: today },
    { label: "เมื่อวาน", from: isoDay(-1), to: isoDay(-1) },
    { label: "7 วัน", from: isoDay(-6), to: today },
    { label: "30 วัน", from: isoDay(-29), to: today },
    { label: "เดือนนี้", from: today.slice(0, 8) + "01", to: today },
  ];
  const chosen = $derived(presets.find((p) => p.from === from && p.to === to));
</script>

<div class="flex flex-wrap items-center gap-2">
  {#each presets as preset (preset.label)}
    <button class="chip" aria-pressed={preset === chosen} onclick={() => ([from, to] = [preset.from, preset.to])}>
      {preset.label}
    </button>
  {/each}
  <input
    type="date"
    class="field w-40"
    aria-label="ตั้งแต่วันที่"
    value={from}
    max={to}
    onchange={(e) => e.currentTarget.value && (from = e.currentTarget.value)}
  />
  <span class="text-muted">ถึง</span>
  <input
    type="date"
    class="field w-40"
    aria-label="ถึงวันที่"
    value={to}
    min={from}
    onchange={(e) => e.currentTarget.value && (to = e.currentTarget.value)}
  />
</div>

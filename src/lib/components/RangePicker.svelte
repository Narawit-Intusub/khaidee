<script lang="ts">
  import { Toggle } from "$lib/components/ui/toggle";
  import { isoDay } from "../format";
  import DatePicker from "./DatePicker.svelte";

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
    <Toggle variant="outline" bind:pressed={() => preset === chosen, () => ([from, to] = [preset.from, preset.to])}>
      {preset.label}
    </Toggle>
  {/each}
  <div class="flex items-center gap-2">
    <!-- เลือกจนช่วงกลับด้าน ให้อีกฝั่งขยับตามมาเป็นวันเดียวกัน -->
    <DatePicker label="ตั้งแต่วันที่" value={from} onpick={(day) => ([from, to] = [day, day > to ? day : to])} />
    <span class="text-muted-foreground">ถึง</span>
    <DatePicker label="ถึงวันที่" value={to} onpick={(day) => ([from, to] = [day < from ? day : from, day])} />
  </div>
</div>

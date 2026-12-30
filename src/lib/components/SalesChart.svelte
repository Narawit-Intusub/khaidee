<script lang="ts">
  import type { DayTotal } from "../api";
  import { baht, date, month, shortDate } from "../format";

  let { days }: { days: DayTotal[] } = $props();

  const HEIGHT = 220;
  const AXIS = 60;
  const FOOT = 26;
  const TOP = 10;

  let width = $state(0);
  let active = $state<number | null>(null);

  // ช่วงยาวเกินสองเดือนรวมเป็นรายเดือน ไม่งั้นแท่งจะบางจนอ่านไม่ออก
  const monthly = $derived(days.length > 62);
  const rows = $derived.by(() => {
    if (!monthly) return days;
    const months = new Map<string, DayTotal>();
    for (const d of days) {
      const key = d.day.slice(0, 7) + "-01";
      const sum = months.get(key) ?? { day: key, sales: 0, profit: 0, bills: 0 };
      sum.sales += d.sales;
      sum.profit += d.profit;
      sum.bills += d.bills;
      months.set(key, sum);
    }
    return [...months.values()];
  });

  /** ขีดแกนเป็นเลขกลม ๆ 3-5 ขีด */
  const step = $derived.by(() => {
    const raw = Math.max(...rows.map((r) => r.sales), 10000) / 4;
    const base = 10 ** Math.floor(Math.log10(raw));
    return [1, 2, 2.5, 5, 10].map((m) => m * base).find((s) => s >= raw) ?? raw;
  });
  const max = $derived(Math.ceil(Math.max(...rows.map((r) => r.sales), 1) / step) * step);
  const ticks = $derived(Array.from({ length: Math.round(max / step) + 1 }, (_, i) => i * step));

  const plot = $derived(Math.max(width - AXIS, 1));
  const band = $derived(plot / rows.length);
  const bar = $derived(Math.max(Math.min(24, band - 2), 1));
  const y = (value: number) => TOP + (HEIGHT - TOP) * (1 - value / max);
  const labelEvery = $derived(Math.ceil(64 / band));

  function column(value: number, index: number) {
    const x = AXIS + band * index + (band - bar) / 2;
    const top = y(value);
    const r = Math.min(4, bar / 2, HEIGHT - top);
    return `M${x} ${HEIGHT}V${top + r}q0 ${-r} ${r} ${-r}h${bar - 2 * r}q${r} 0 ${r} ${r}V${HEIGHT}z`;
  }

  const name = (day: string) => (monthly ? month(day) : date(day));
  const describe = (r: DayTotal) =>
    `${name(r.day)} ขาย ${baht(r.sales)} บาท กำไร ${baht(r.profit)} บาท ${r.bills} บิล`;
</script>

<div class="relative" bind:clientWidth={width}>
  {#if width}
    <svg {width} height={HEIGHT + FOOT} role="group" aria-label="กราฟยอดขาย{monthly ? 'รายเดือน' : 'รายวัน'}">
      {#each ticks as tick (tick)}
        <line x1={AXIS} x2={width} y1={y(tick)} y2={y(tick)} stroke="var(--border)" />
        <text x={AXIS - 10} y={y(tick) + 4} text-anchor="end" font-size="12" fill="var(--muted-foreground)">
          {(tick / 100).toLocaleString("en-US")}
        </text>
      {/each}
      {#each rows as row, i (row.day)}
        {#if row.sales > 0}
          <path d={column(row.sales, i)} fill="var(--primary)" opacity={active === null || active === i ? 1 : 0.45} />
        {/if}
        {#if i % labelEvery === 0}
          <text
            x={AXIS + band * (i + 0.5)}
            y={HEIGHT + 19}
            text-anchor="middle"
            font-size="12"
            fill="var(--muted-foreground)">{monthly ? month(row.day) : shortDate(row.day)}</text
          >
        {/if}
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <rect
          x={AXIS + band * i}
          y="0"
          width={band}
          height={HEIGHT}
          fill="transparent"
          class="outline-none"
          tabindex="0"
          role="img"
          aria-label={describe(row)}
          onpointerenter={() => (active = i)}
          onpointerleave={() => (active = null)}
          onfocus={() => (active = i)}
          onblur={() => (active = null)}
        />
      {/each}
    </svg>
    {#if active !== null && rows[active]}
      {const row = $derived(rows[active]!)}
      {const x = $derived(AXIS + band * (active + 0.5))}
      <div
        class="pointer-events-none absolute top-0 z-10 w-44 rounded-lg border border-border bg-card px-3 py-2 shadow-lg"
        style:left="{x + 192 > width ? x - 188 : x + 14}px"
      >
        <div class="text-sm text-muted-foreground">{name(row.day)}</div>
        <div class="text-lg font-semibold">{baht(row.sales)}</div>
        <div class="text-sm text-muted-foreground">กำไร {baht(row.profit)}</div>
        <div class="text-sm text-muted-foreground">{row.bills} บิล</div>
      </div>
    {/if}
  {/if}
</div>

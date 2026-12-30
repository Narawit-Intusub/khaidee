<script lang="ts">
  import { api, type Movement, type Product, type StockSummary } from "../lib/api";
  import Icon from "../lib/components/Icon.svelte";
  import StockDialog from "../lib/components/StockDialog.svelte";
  import { baht, dateTime, qty } from "../lib/format";
  import { onScan } from "../lib/scanner";
  import { inPacks, isLow, shop } from "../lib/store.svelte";

  const kinds = { receive: "รับเข้า", adjust: "ปรับยอด", sale: "ขาย", void: "ยกเลิกบิล" };

  let tab = $state<"levels" | "history">("levels");
  let lowOnly = $state(false);
  let search = $state("");
  let dialog = $state.raw<{ product: Product; mode: "receive" | "adjust"; pack?: boolean } | null>(null);
  let historyOf = $state.raw<Product | null>(null);
  let summary = $state.raw<StockSummary | null>(null);
  let movements = $state.raw<Movement[]>([]);

  const text = $derived(search.trim().toLowerCase());
  const found = $derived(
    shop.active.filter(
      (p) => (!lowOnly || isLow(p)) && (p.name.toLowerCase().includes(text) || p.barcode?.includes(text) || p.pack?.barcode?.includes(text)),
    ),
  );

  async function load() {
    try {
      [summary, movements] = await Promise.all([api.stockSummary(), api.movements(historyOf?.id ?? null)]);
    } catch (error) {
      shop.toast(String(error), true);
    }
  }
  $effect(() => void load());
  $effect(() =>
    onScan((code) => {
      const found = shop.byBarcode(code);
      if (found?.product.active) dialog = { ...found, mode: "receive" };
      else shop.toast(`ไม่พบบาร์โค้ด ${code}`, true);
    }),
  );

  function showHistory(product: Product | null) {
    historyOf = product;
    tab = "history";
  }
</script>

<div class="flex h-full flex-col gap-4 p-5">
  <header class="flex items-center gap-3">
    <h1 class="text-2xl font-semibold">สต็อก</h1>
    <div class="mr-auto ml-3 flex gap-2" role="group" aria-label="มุมมอง">
      <button class="chip" aria-pressed={tab === "levels"} onclick={() => (tab = "levels")}>คงเหลือ</button>
      <button class="chip" aria-pressed={tab === "history"} onclick={() => showHistory(null)}>ประวัติเข้าออก</button>
    </div>
    {#if tab === "levels"}
      <button class="chip" aria-pressed={lowOnly} onclick={() => (lowOnly = !lowOnly)}>
        ใกล้หมด {shop.lowCount}
      </button>
      <input class="field w-64" bind:value={search} placeholder="ค้นหา หรือยิงเพื่อรับเข้า" aria-label="ค้นหาสินค้า" />
    {:else if historyOf}
      <button class="chip gap-2" onclick={() => showHistory(null)}>{historyOf.name}<Icon name="close" size={16} /></button>
    {/if}
  </header>

  {#if summary && tab === "levels"}
    <p class="text-muted">
      สินค้า <b class="font-semibold text-ink">{summary.product_count}</b> รายการ มูลค่าตามทุน
      <b class="font-semibold text-ink">{baht(summary.value)}</b> บาท
    </p>
  {/if}

  <div class="panel min-h-0 flex-1 overflow-auto">
    {#if tab === "levels"}
      {#if found.length === 0}
        <p class="mt-24 text-center text-muted">{lowOnly ? "ไม่มีสินค้าใกล้หมด" : "ไม่พบสินค้า"}</p>
      {:else}
        <table class="table">
          <thead>
            <tr><th>ชื่อสินค้า</th><th class="num">คงเหลือ</th><th class="num">จุดเตือน</th><th></th></tr>
          </thead>
          <tbody>
            {#each found as product (product.id)}
              <tr>
                <td class="font-medium">{product.name}</td>
                <td class="num text-lg font-semibold">
                  <span class={["inline-flex items-center gap-2", isLow(product) && "text-warn"]}>
                    {#if isLow(product)}<Icon name="warning" size={17} />{/if}
                    {qty(product.stock)}
                    <span class="text-base font-normal text-muted">{product.unit}</span>
                  </span>
                  {#if inPacks(product)}<span class="block text-sm font-normal text-muted">{inPacks(product)}</span>{/if}
                </td>
                <td class="num text-muted">{qty(product.low_stock)}</td>
                <td class="w-px">
                  <div class="flex gap-2">
                    <button class="btn" onclick={() => (dialog = { product, mode: "receive" })}>รับเข้า</button>
                    <button class="btn" onclick={() => (dialog = { product, mode: "adjust" })}>ปรับยอด</button>
                    <button
                      class="btn-icon"
                      onclick={() => showHistory(product)}
                      title="ประวัติ"
                      aria-label="ประวัติ {product.name}"><Icon name="history" /></button
                    >
                  </div>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    {:else if movements.length === 0}
      <p class="mt-24 text-center text-muted">ยังไม่มีการเคลื่อนไหว</p>
    {:else}
      <table class="table">
        <thead>
          <tr>
            <th>เวลา</th><th>สินค้า</th><th>รายการ</th><th class="num">จำนวน</th><th class="num">คงเหลือ</th>
            <th>หมายเหตุ</th>
          </tr>
        </thead>
        <tbody>
          {#each movements as m (m.id)}
            <tr>
              <td class="whitespace-nowrap text-muted">{dateTime(m.created_at)}</td>
              <td class="font-medium">{m.product_name}</td>
              <td class="whitespace-nowrap">{kinds[m.kind]}</td>
              <td class={["num font-semibold", m.qty > 0 && "text-accent"]}>{m.qty > 0 ? "+" : ""}{qty(m.qty)}</td>
              <td class="num">{qty(m.balance)} {m.unit}</td>
              <td class="text-muted">{[m.receipt_no, m.note].filter(Boolean).join(" ")}</td>
            </tr>
          {/each}
        </tbody>
      </table>
      {#if movements.length === 300}
        <p class="p-4 text-center text-muted">แสดง 300 รายการล่าสุด</p>
      {/if}
    {/if}
  </div>
</div>

{#if dialog}
  <StockDialog {...dialog} onclose={() => (dialog = null)} ondone={load} />
{/if}

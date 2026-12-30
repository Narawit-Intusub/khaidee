<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Toggle } from "$lib/components/ui/toggle";
  import { Input } from "$lib/components/ui/input";
  import * as Card from "$lib/components/ui/card";
  import * as Table from "$lib/components/ui/table";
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
      <Toggle variant="outline" bind:pressed={() => tab === "levels", () => (tab = "levels")}>คงเหลือ</Toggle>
      <Toggle variant="outline" bind:pressed={() => tab === "history", () => showHistory(null)}>ประวัติเข้าออก</Toggle>
    </div>
    {#if tab === "levels"}
      <Toggle variant="outline" bind:pressed={() => lowOnly, () => (lowOnly = !lowOnly)}>
        ใกล้หมด {shop.lowCount}
      </Toggle>
      <Input class="w-64" bind:value={search} placeholder="ค้นหา หรือยิงเพื่อรับเข้า" aria-label="ค้นหาสินค้า" />
    {:else if historyOf}
      <Button variant="outline" size="sm" class="gap-2" onclick={() => showHistory(null)}>{historyOf.name}<Icon name="close" size={16} /></Button>
    {/if}
  </header>

  {#if summary && tab === "levels"}
    <p class="text-muted-foreground">
      สินค้า <b class="font-semibold text-foreground">{summary.product_count}</b> รายการ มูลค่าตามทุน
      <b class="font-semibold text-foreground">{baht(summary.value)}</b> บาท
    </p>
  {/if}

  <Card.Root class="gap-0 p-0 min-h-0 flex-1 overflow-auto">
    {#if tab === "levels"}
      {#if found.length === 0}
        <p class="mt-24 text-center text-muted-foreground">{lowOnly ? "ไม่มีสินค้าใกล้หมด" : "ไม่พบสินค้า"}</p>
      {:else}
        <Table.Root>
          <Table.Header>
            <Table.Row><Table.Head>ชื่อสินค้า</Table.Head><Table.Head class="text-right whitespace-nowrap">คงเหลือ</Table.Head><Table.Head class="text-right whitespace-nowrap">จุดเตือน</Table.Head><Table.Head></Table.Head></Table.Row>
          </Table.Header>
          <Table.Body>
            {#each found as product (product.id)}
              <Table.Row>
                <Table.Cell class="font-medium">{product.name}</Table.Cell>
                <Table.Cell class="text-right whitespace-nowrap text-lg font-semibold">
                  <span class={["inline-flex items-center gap-2", isLow(product) && "text-warning"]}>
                    {#if isLow(product)}<Icon name="warning" size={17} />{/if}
                    {qty(product.stock)}
                    <span class="text-base font-normal text-muted-foreground">{product.unit}</span>
                  </span>
                  {#if inPacks(product)}<span class="block text-sm font-normal text-muted-foreground">{inPacks(product)}</span>{/if}
                </Table.Cell>
                <Table.Cell class="text-right whitespace-nowrap text-muted-foreground">{qty(product.low_stock)}</Table.Cell>
                <Table.Cell class="w-px">
                  <div class="flex gap-2">
                    <Button variant="outline" onclick={() => (dialog = { product, mode: "receive" })}>รับเข้า</Button>
                    <Button variant="outline" onclick={() => (dialog = { product, mode: "adjust" })}>ปรับยอด</Button>
                    <Button variant="ghost" size="icon"
                      onclick={() => showHistory(product)}
                      title="ประวัติ"
                      aria-label="ประวัติ {product.name}"><Icon name="history" /></Button
                    >
                  </div>
                </Table.Cell>
              </Table.Row>
            {/each}
          </Table.Body>
        </Table.Root>
      {/if}
    {:else if movements.length === 0}
      <p class="mt-24 text-center text-muted-foreground">ยังไม่มีการเคลื่อนไหว</p>
    {:else}
      <Table.Root>
        <Table.Header>
          <Table.Row>
            <Table.Head>เวลา</Table.Head><Table.Head>สินค้า</Table.Head><Table.Head>รายการ</Table.Head><Table.Head class="text-right whitespace-nowrap">จำนวน</Table.Head><Table.Head class="text-right whitespace-nowrap">คงเหลือ</Table.Head>
            <Table.Head>หมายเหตุ</Table.Head>
          </Table.Row>
        </Table.Header>
        <Table.Body>
          {#each movements as m (m.id)}
            <Table.Row>
              <Table.Cell class="whitespace-nowrap text-muted-foreground">{dateTime(m.created_at)}</Table.Cell>
              <Table.Cell class="font-medium">{m.product_name}</Table.Cell>
              <Table.Cell class="whitespace-nowrap">{kinds[m.kind]}</Table.Cell>
              <Table.Cell class={["text-right whitespace-nowrap font-semibold", m.qty > 0 && "text-primary"]}>{m.qty > 0 ? "+" : ""}{qty(m.qty)}</Table.Cell>
              <Table.Cell class="text-right whitespace-nowrap">{qty(m.balance)} {m.unit}</Table.Cell>
              <Table.Cell class="text-muted-foreground">{[m.receipt_no, m.note].filter(Boolean).join(" ")}</Table.Cell>
            </Table.Row>
          {/each}
        </Table.Body>
      </Table.Root>
      {#if movements.length === 300}
        <p class="p-4 text-center text-muted-foreground">แสดง 300 รายการล่าสุด</p>
      {/if}
    {/if}
  </Card.Root>
</div>

{#if dialog}
  <StockDialog {...dialog} onclose={() => (dialog = null)} ondone={load} />
{/if}

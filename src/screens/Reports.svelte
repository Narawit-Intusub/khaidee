<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Toggle } from "$lib/components/ui/toggle";
  import * as Card from "$lib/components/ui/card";
  import * as Table from "$lib/components/ui/table";
  import { api, type Report } from "../lib/api";
  import Icon from "../lib/components/Icon.svelte";
  import MonthDialog from "../lib/components/MonthDialog.svelte";
  import RangePicker from "../lib/components/RangePicker.svelte";
  import SalesChart from "../lib/components/SalesChart.svelte";
  import { baht, date, isoDay, qty } from "../lib/format";
  import { isLow, shop } from "../lib/store.svelte";

  let from = $state(isoDay(-6));
  let to = $state(isoDay());
  let report = $state.raw<Report | null>(null);
  let error = $state("");
  let asTable = $state(false);
  let monthly = $state(false);
  let version = 0;

  $effect(() => {
    const mine = ++version;
    api.report(from, to).then(
      (r) => {
        if (mine !== version) return;
        report = r;
        error = "";
      },
      (e) => {
        if (mine === version) error = String(e);
      },
    );
  });

  const low = $derived(shop.active.filter(isLow).sort((a, b) => a.stock - b.stock));
  const hasCredit = $derived(!!report && report.credit + report.repaid_cash + report.repaid_promptpay > 0);
  const best = $derived(Math.max(...(report?.top.map((t) => t.amount) ?? []), 1));
</script>

<!-- ใส่สีเฉพาะตัวเลขที่สีบอกความหมายได้ จำนวนบิลกับเงินที่รับเป็นข้อมูลธรรมดา จึงไม่ใส่ -->
{#snippet stat(label: string, value: string, note = "", color = "")}
  <div class="px-5 py-4">
    <div class="text-sm text-muted-foreground">{label}</div>
    <div class={["text-2xl font-semibold", color]}>{value}</div>
    {#if note}<div class="text-sm text-muted-foreground">{note}</div>{/if}
  </div>
{/snippet}

<div class="h-full overflow-y-auto p-5">
  <header class="flex flex-wrap items-center justify-between gap-3">
    <div class="flex items-center gap-4">
      <h1 class="text-2xl font-semibold">สรุปยอดขาย</h1>
      <Button variant="outline" onclick={() => (monthly = true)}><Icon name="pdf" />สรุปรายเดือน (PDF)</Button>
    </div>
    <RangePicker bind:from bind:to />
  </header>

  {#if error}<p class="mt-4 rounded-lg bg-destructive/10 px-4 py-3 text-destructive" role="alert">{error}</p>{/if}

  {#if report}
    <div
      class={[
        "panel mt-4 grid divide-x divide-border",
        hasCredit ? "grid-cols-[1.5fr_1.1fr_0.8fr_1.1fr_1.1fr]" : "grid-cols-[1.5fr_1.2fr_1fr_1fr]",
      ]}
    >
      <div class="px-5 py-4">
        <div class="text-sm text-muted-foreground">ยอดขาย (บาท)</div>
        <div class="text-5xl leading-tight font-bold text-primary">{baht(report.sales)}</div>
        {#if report.vat}<div class="text-sm text-muted-foreground">เป็น VAT {baht(report.vat)}</div>{/if}
      </div>
      {@render stat(
        "กำไร",
        baht(report.profit),
        `ทุน ${baht(report.cost)}`,
        report.profit > 0 ? "text-success" : report.profit < 0 ? "text-destructive" : "",
      )}
      {@render stat("จำนวนบิล", report.bills.toLocaleString("en-US"), report.voided ? `ยกเลิก ${report.voided} บิล` : "")}
      {@render stat(
        "เงินสดที่ได้รับ",
        baht(report.cash + report.repaid_cash),
        `พร้อมเพย์ ${baht(report.promptpay + report.repaid_promptpay)}`,
      )}
      {#if hasCredit}
        {@render stat(
          "เซ็นไว้",
          baht(report.credit),
          `รับชำระคืน ${baht(report.repaid_cash + report.repaid_promptpay)}`,
          report.credit > 0 ? "text-warning" : "",
        )}
      {/if}
    </div>

    {#if report.no_cost}
      <p class="mt-3 rounded-lg bg-warning/15 px-4 py-2.5 text-warning">
        มีของไม่มีบาร์โค้ดที่ใส่ราคาเอง {baht(report.no_cost)} บาท ระบบไม่รู้ต้นทุน กำไรจริงจึงต่ำกว่าที่แสดง
      </p>
    {/if}

    <Card.Root class="gap-0 mt-4 p-5">
      <div class="mb-3 flex items-center justify-between">
        <h2 class="text-lg font-semibold">{report.days.length > 62 && !asTable ? "ยอดขายแต่ละเดือน" : "ยอดขายแต่ละวัน"} (บาท)</h2>
        <Toggle variant="outline" bind:pressed={() => asTable, () => (asTable = !asTable)}>ดูเป็นตาราง</Toggle>
      </div>
      {#if asTable}
        <div class="max-h-72 overflow-auto">
          <Table.Root>
            <Table.Header><Table.Row><Table.Head>วันที่</Table.Head><Table.Head class="text-right whitespace-nowrap">ยอดขาย</Table.Head><Table.Head class="text-right whitespace-nowrap">กำไร</Table.Head><Table.Head class="text-right whitespace-nowrap">บิล</Table.Head></Table.Row></Table.Header>
            <Table.Body>
              {#each report.days as day (day.day)}
                <Table.Row>
                  <Table.Cell>{date(day.day)}</Table.Cell><Table.Cell class="text-right whitespace-nowrap">{baht(day.sales)}</Table.Cell>
                  <Table.Cell class="text-right whitespace-nowrap">{baht(day.profit)}</Table.Cell><Table.Cell class="text-right whitespace-nowrap">{day.bills}</Table.Cell>
                </Table.Row>
              {/each}
            </Table.Body>
          </Table.Root>
        </div>
      {:else}
        <SalesChart days={report.days} />
      {/if}
    </Card.Root>

    <div class="mt-4 grid grid-cols-2 items-start gap-4">
      <Card.Root class="gap-0 p-5">
        <h2 class="text-lg font-semibold">ขายดี</h2>
        <p class="mb-3 text-sm text-muted-foreground">เรียงตามยอดขาย ก่อนหักส่วนลดท้ายบิล</p>
        {#each report.top as item (`${item.product_id} ${item.name}`)}
          <div class="py-1.5">
            <div class="flex justify-between gap-3">
              <span class="truncate">{item.name} <span class="text-sm text-muted-foreground">{qty(item.qty)} {item.unit}</span></span>
              <span class="font-semibold">{baht(item.amount)}</span>
            </div>
            <div class="mt-1 h-1.5 rounded-r bg-primary" style:width="{Math.max((item.amount / best) * 100, 0.5)}%"></div>
          </div>
        {:else}
          <p class="py-6 text-center text-muted-foreground">ยังไม่มียอดขายในช่วงนี้</p>
        {/each}
      </Card.Root>
      <Card.Root class="gap-0 p-5">
        <h2 class="mb-3 text-lg font-semibold">ใกล้หมดตอนนี้</h2>
        {#each low.slice(0, 12) as product (product.id)}
          <div class="flex justify-between gap-3 py-1.5">
            <span class="truncate">{product.name}</span>
            <span class="font-semibold whitespace-nowrap text-warning">
              {product.stock <= 0 ? "หมด" : "เหลือ"}
              {product.stock === 0 ? "" : `${qty(product.stock)} ${product.unit}`}
            </span>
          </div>
        {:else}
          <p class="py-6 text-center text-muted-foreground">ของครบทุกรายการ</p>
        {/each}
        {#if low.length > 12}
          <Button variant="outline" class="mt-3 w-full" onclick={() => (shop.screen = "stock")}>ดูทั้งหมด {low.length} รายการ</Button>
        {/if}
      </Card.Root>
    </div>
  {/if}
</div>

{#if monthly}<MonthDialog start={to} onclose={() => (monthly = false)} />{/if}

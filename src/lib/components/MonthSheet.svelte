<script lang="ts">
  import type { Report, Settings } from "../api";
  import { baht, date, isoDay, monthName, qty } from "../format";

  let { from, to, report, settings }: { from: string; to: string; report: Report; settings: Settings } = $props();

  const cash = $derived(report.cash + report.repaid_cash);
  const promptpay = $derived(report.promptpay + report.repaid_promptpay);
  const repaid = $derived(report.repaid_cash + report.repaid_promptpay);
  const loss = $derived(report.profit < 0);
</script>

{#snippet row(label: string, value: string, strong = false)}
  <div class={["flex justify-between gap-4 py-1.5", strong && "border-t border-[#b8cadf] font-bold"]}>
    <span>{label}</span><span class="whitespace-nowrap">{value}</span>
  </div>
{/snippet}

<!-- เอกสาร A4 พื้นขาวเสมอ ไม่ตามโหมดมืดของโปรแกรม -->
<article class="sheet">
  <header class="flex items-end justify-between gap-6 border-b-2 border-[#0f4a94] pb-4">
    <div>
      <div class="text-[15px]">{settings.shop_name}</div>
      <h1 class="text-[26px] leading-tight font-bold">สรุปยอดขาย {monthName(from)}</h1>
    </div>
    <div class="text-right text-[13px] whitespace-nowrap text-[#4a5d76]">
      <div>{date(from)} ถึง {date(to)}</div>
      <div>ออกเมื่อ {date(isoDay())}</div>
    </div>
  </header>

  <div class="mt-6 grid grid-cols-[1.4fr_1.2fr_0.8fr] gap-6">
    <div>
      <div class="text-[#4a5d76]">ยอดขาย (บาท)</div>
      <div class="text-[34px] leading-tight font-bold text-[#1560b8]">{baht(report.sales)}</div>
    </div>
    <div>
      <div class="text-[#4a5d76]">{loss ? "ขาดทุน" : "กำไร"} (บาท)</div>
      <div class={["text-[34px] leading-tight font-bold", loss ? "text-[#b3261e]" : report.profit > 0 && "text-[#17693c]"]}>
        {baht(Math.abs(report.profit))}
      </div>
    </div>
    <div>
      <div class="text-[#4a5d76]">จำนวนบิล</div>
      <div class="text-[34px] leading-tight font-bold">{report.bills.toLocaleString("en-US")}</div>
    </div>
  </div>

  <div class="mt-8 grid grid-cols-2 gap-10">
    <section>
      <h2>ที่มาของกำไร</h2>
      {@render row("ยอดขาย", baht(report.sales))}
      {#if report.vat}{@render row("หัก VAT", baht(-report.vat))}{/if}
      {@render row("หักทุนสินค้า", baht(-report.cost))}
      {@render row(loss ? "ขาดทุน" : "กำไร", baht(Math.abs(report.profit)), true)}
    </section>
    <section>
      <h2>เงินที่ได้รับจริง</h2>
      {@render row("เงินสด", baht(cash))}
      {@render row("พร้อมเพย์", baht(promptpay))}
      {@render row("รวม", baht(cash + promptpay), true)}
      {#if repaid}<p class="text-[13px] text-[#4a5d76]">รวมเงินที่ลูกค้ามาจ่ายหนี้ {baht(repaid)}</p>{/if}
      {#if report.credit}
        <p class="text-[13px] font-semibold text-[#8a4b00]">ขายแบบเซ็นไว้ในเดือนนี้ {baht(report.credit)}</p>
      {/if}
    </section>
  </div>

  <section class="mt-8">
    <h2>สินค้าขายดี 5 อันดับ</h2>
    {#each report.top.slice(0, 5) as item, index (index)}
      <div class="grid grid-cols-[1.5rem_1fr_auto_7rem] gap-3 border-b border-[#dde6f0] py-1.5">
        <span class="text-[#4a5d76]">{index + 1}</span>
        <span>{item.name}</span>
        <span class="whitespace-nowrap text-[#4a5d76]">{qty(item.qty)} {item.unit}</span>
        <span class="text-right font-semibold">{baht(item.amount)}</span>
      </div>
    {:else}
      <p class="py-2 text-[#4a5d76]">ไม่มียอดขายในเดือนนี้</p>
    {/each}
  </section>

  {#if report.no_cost}
    <p class="mt-6 text-[13px] text-[#8a4b00]">
      มีของไม่มีบาร์โค้ดที่ใส่ราคาเอง {baht(report.no_cost)} บาท ระบบไม่รู้ต้นทุน กำไรจริงจึงต่ำกว่าที่แสดง
    </p>
  {/if}
</article>

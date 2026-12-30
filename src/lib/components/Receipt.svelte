<script lang="ts">
  import type { Sale, Settings } from "../api";
  import { baht, dateTime, qty } from "../format";

  let { sale, settings }: { sale: Sale; settings: Settings } = $props();

  // ใช้หัวใบกำกับภาษีได้เฉพาะบิลที่คิด VAT และร้านมีเลขผู้เสียภาษี
  const taxInvoice = $derived(sale.vat_mode !== "none" && settings.tax_id !== "");
</script>

{#snippet row(label: string, value: string, strong = false)}
  <div class={["flex justify-between gap-2", strong && "font-bold"]}>
    <span>{label}</span><span class="whitespace-nowrap">{value}</span>
  </div>
{/snippet}

<article class="receipt" style:width="{settings.paper_mm - 8}mm">
  <header class="text-center">
    <div class="text-[15px] font-bold">{settings.shop_name}</div>
    {#if settings.address}<div class="whitespace-pre-line">{settings.address}</div>{/if}
    {#if settings.phone}<div>โทร {settings.phone}</div>{/if}
    {#if taxInvoice}<div>เลขประจำตัวผู้เสียภาษี {settings.tax_id}</div>{/if}
    <div class="mt-1 font-semibold">{sale.pay_method === "credit" ? "บิลเซ็นไว้ก่อน" : "ใบเสร็จรับเงิน"}</div>
    {#if taxInvoice}<div class="font-semibold">ใบกำกับภาษีอย่างย่อ</div>{/if}
  </header>
  {#if sale.voided_at}
    <div class="my-1 border border-black text-center text-[15px] font-bold">ยกเลิกแล้ว</div>
  {/if}
  <hr />
  {@render row("เลขที่", sale.receipt_no)}
  {@render row("วันที่", dateTime(sale.created_at))}
  <hr />
  {#each sale.items as item, index (index)}
    <div>
      <div>{item.name}</div>
      {@render row(
        `${qty(item.qty)} ${item.unit} × ${baht(item.price)}`,
        baht(item.line_total + item.discount),
      )}
      {#if item.discount}{@render row("ส่วนลด", `−${baht(item.discount)}`)}{/if}
    </div>
  {/each}
  <hr />
  {#if sale.discount || sale.vat_mode === "excluded"}{@render row("รวม", baht(sale.subtotal))}{/if}
  {#if sale.discount}{@render row("ส่วนลดท้ายบิล", `−${baht(sale.discount)}`)}{/if}
  {#if sale.vat_mode === "excluded"}{@render row("VAT 7%", baht(sale.vat))}{/if}
  <div class="text-[16px]">{@render row("ยอดสุทธิ", baht(sale.total), true)}</div>
  {#if sale.vat_mode === "included"}
    {@render row("มูลค่าก่อน VAT", baht(sale.total - sale.vat))}
    {@render row("VAT 7% (รวมในราคาแล้ว)", baht(sale.vat))}
  {/if}
  <hr />
  {#if sale.pay_method === "cash"}
    {@render row("เงินสด", baht(sale.received))}
    {@render row("เงินทอน", baht(sale.change))}
  {:else if sale.pay_method === "promptpay"}
    {@render row("พร้อมเพย์", baht(sale.total))}
  {:else}
    {@render row("ยอดที่เซ็นไว้", baht(sale.total), true)}
    {@render row("ชื่อ", sale.customer_name ?? "")}
    <div class="mt-7">ลงชื่อ ....................................</div>
  {/if}
  {#if settings.receipt_footer}
    <div class="mt-3 text-center whitespace-pre-line">{settings.receipt_footer}</div>
  {/if}
</article>

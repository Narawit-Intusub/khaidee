<script lang="ts">
  import { tick } from "svelte";
  import { shop } from "../store.svelte";
  import MonthSheet from "./MonthSheet.svelte";
  import Receipt from "./Receipt.svelte";

  $effect(() => {
    if (shop.printing) void print();
  });

  async function print() {
    await tick();
    await document.fonts.ready;
    // หยุดรอที่บรรทัดนี้จนกว่าหน้าต่างพิมพ์จะปิด
    window.print();
    shop.printing = null;
  }
</script>

<div id="print-root" aria-hidden="true">
  {#if shop.printing && shop.settings}
    <Receipt sale={shop.printing} settings={shop.settings} />
  {:else if shop.sheet && shop.settings}
    <MonthSheet {...shop.sheet} settings={shop.settings} />
  {/if}
</div>

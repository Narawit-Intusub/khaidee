<script lang="ts" module>
  import sell from "@lucide/svelte/icons/shopping-cart";
  import products from "@lucide/svelte/icons/package";
  import stock from "@lucide/svelte/icons/warehouse";
  import bills from "@lucide/svelte/icons/receipt-text";
  import debts from "@lucide/svelte/icons/notebook-pen";
  import reports from "@lucide/svelte/icons/chart-column";
  import settings from "@lucide/svelte/icons/settings-2";
  import barcode from "@lucide/svelte/icons/scan-barcode";
  import calendar from "@lucide/svelte/icons/calendar";
  import search from "@lucide/svelte/icons/search";
  import plus from "@lucide/svelte/icons/plus";
  import minus from "@lucide/svelte/icons/minus";
  import close from "@lucide/svelte/icons/x";
  import trash from "@lucide/svelte/icons/trash-2";
  import tag from "@lucide/svelte/icons/tag";
  import print from "@lucide/svelte/icons/printer";
  import warning from "@lucide/svelte/icons/triangle-alert";
  import save from "@lucide/svelte/icons/save";
  import back from "@lucide/svelte/icons/undo-2";
  import check from "@lucide/svelte/icons/check";
  import edit from "@lucide/svelte/icons/pencil";
  import history from "@lucide/svelte/icons/history";

  import previous from "@lucide/svelte/icons/chevron-left";
  import next from "@lucide/svelte/icons/chevron-right";
  import pdf from "@lucide/svelte/icons/file-text";

  const icons = {
    sell, products, stock, bills, debts, reports, settings, barcode, calendar, search, plus, minus, close, trash, tag, print,
    warning, save, back, check, edit, history, previous, next, pdf,
  };
  export type IconName = keyof typeof icons;
</script>

<script lang="ts">
  let { name, size = 20 }: { name: IconName; size?: number } = $props();
  const Shape = $derived(icons[name]);
</script>

<Shape {size} class="shrink-0" aria-hidden="true" />

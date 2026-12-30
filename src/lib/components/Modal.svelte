<script lang="ts">
  import type { Snippet } from "svelte";
  import { onScan } from "../scanner";
  import Icon from "./Icon.svelte";

  let {
    title,
    width = "32rem",
    onclose,
    onscan = () => {},
    children,
  }: {
    title: string;
    width?: string;
    onclose: () => void;
    /** ค่าเริ่มต้นคือไม่รับการยิงบาร์โค้ดขณะหน้าต่างเปิดอยู่ */
    onscan?: (code: string) => void;
    children: Snippet;
  } = $props();

  function open(dialog: HTMLDialogElement) {
    dialog.showModal();
    dialog.querySelector<HTMLElement>("[data-autofocus]")?.focus();
    const stop = onScan((code) => onscan(code));
    return () => {
      stop();
      dialog.close();
    };
  }
</script>

<dialog
  {@attach open}
  oncancel={(e) => {
    e.preventDefault();
    onclose();
  }}
  style:width
  class="m-auto max-h-[92vh] scroll-pb-32 max-w-[94vw] rounded-2xl border border-line bg-panel p-0 text-ink shadow-2xl backdrop:bg-black/45"
>
  <header class="flex items-center justify-between gap-4 pt-4 pr-3 pl-6">
    <h2 class="text-xl font-semibold">{title}</h2>
    <button class="btn-icon" onclick={onclose} aria-label="ปิด"><Icon name="close" /></button>
  </header>
  <div class="px-6 pt-3 pb-6">{@render children()}</div>
</dialog>

<script lang="ts">
  import type { Snippet } from "svelte";
  import { Button } from "$lib/components/ui/button";
  import * as Dialog from "$lib/components/ui/dialog";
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

  let content = $state<HTMLElement | null>(null);
  const before = document.activeElement;

  $effect(() => onScan((code) => onscan(code)));

  function focusFirst(event: Event) {
    const first = content?.querySelector<HTMLElement>("[data-autofocus]");
    if (!first) return;
    event.preventDefault();
    first.focus();
  }

  /** คืนเคอร์เซอร์ให้ที่เดิม เว้นแต่หน้าจอย้ายไปที่อื่นแล้ว เช่น ช่องบาร์โค้ด */
  function restore(event: Event) {
    event.preventDefault();
    const active = document.activeElement;
    if ((!active || active === document.body) && before instanceof HTMLElement && before.isConnected) before.focus();
  }
</script>

<Dialog.Root bind:open={() => true, (open) => !open && onclose()}>
  <!-- กดนอกหน้าต่างแล้วไม่ปิด กันข้อมูลที่กรอกไว้หาย -->
  <Dialog.Content
    bind:ref={content}
    showCloseButton={false}
    interactOutsideBehavior="ignore"
    onOpenAutoFocus={focusFirst}
    onCloseAutoFocus={restore}
    aria-describedby={undefined}
    style="width: {width}"
    class="block max-h-[92vh] max-w-[94vw] scroll-pb-32 overflow-y-auto p-0 text-base shadow-lg sm:max-w-[94vw]"
  >
    <Dialog.Header class="flex-row items-center justify-between gap-4 pt-4 pr-3 pl-6">
      <Dialog.Title class="text-xl font-semibold">{title}</Dialog.Title>
      <Button variant="ghost" size="icon" onclick={onclose} aria-label="ปิด"><Icon name="close" /></Button>
    </Dialog.Header>
    <div class="px-6 pt-3 pb-6">{@render children()}</div>
  </Dialog.Content>
</Dialog.Root>

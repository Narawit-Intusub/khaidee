<script lang="ts">
  import { api } from "../api";
  import { baht } from "../format";
  import { shop } from "../store.svelte";
  import Modal from "./Modal.svelte";

  let {
    total,
    confirmLabel = "เงินเข้าแล้ว บันทึกบิล",
    onconfirm,
    onclose,
  }: { total: number; confirmLabel?: string; /** บันทึกบิล โยนข้อผิดพลาดถ้าไม่สำเร็จ */ onconfirm: () => Promise<void>; onclose: () => void } =
    $props();

  const id = shop.settings?.promptpay_id ?? "";
  let busy = $state(false);
  let error = $state("");

  async function confirm() {
    if (busy) return;
    busy = true;
    try {
      await onconfirm();
      onclose();
    } catch (e) {
      error = String(e);
    }
    busy = false;
  }
</script>

<Modal title="สแกนจ่ายพร้อมเพย์" width="26rem" {onclose}>
  <div class="flex flex-col items-center text-center">
    <p class="text-5xl font-bold">{baht(total)}</p>
    {#await api.promptpayQr(id, total)}
      <div class="mt-4 size-64"></div>
    {:then svg}
      <!-- QR ต้องอยู่บนพื้นขาวเสมอ แม้อยู่ในโหมดมืด -->
      <div class="mt-4 overflow-hidden rounded-xl border border-line bg-white [&>svg]:size-64">{@html svg}</div>
    {:catch e}
      <p class="mt-4 text-danger">{e}</p>
    {/await}
    <p class="mt-3 font-medium">พร้อมเพย์ {id}</p>
    <p class="text-muted">ดูในแอปธนาคารว่าเงินเข้าแล้ว จึงกดยืนยัน</p>
  </div>
  {#if error}<p class="mt-3 rounded-lg bg-danger-soft px-4 py-3 text-danger" role="alert">{error}</p>{/if}
  <div class="mt-5 grid grid-cols-[auto_1fr] gap-3">
    <button class="btn min-h-14" onclick={onclose}>ยังไม่จ่าย</button>
    <button class="btn btn-primary min-h-14 text-lg" disabled={busy} onclick={confirm}>{confirmLabel}</button>
  </div>
</Modal>

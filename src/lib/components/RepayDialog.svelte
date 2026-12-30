<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Toggle } from "$lib/components/ui/toggle";
  import { Label } from "$lib/components/ui/label";
  import { api, type Customer } from "../api";
  import { baht } from "../format";
  import { shop } from "../store.svelte";
  import Modal from "./Modal.svelte";
  import NumberField from "./NumberField.svelte";
  import QrDialog from "./QrDialog.svelte";

  let { customer, onclose }: { customer: Customer; onclose: () => void } = $props();

  // svelte-ignore state_referenced_locally
  let amount = $state<number | null>(customer.balance);
  let method = $state<"cash" | "promptpay">("cash");
  let scanning = $state(false);
  let busy = $state(false);
  let error = $state("");

  const canQr = $derived(!!shop.settings?.promptpay_id);
  const valid = $derived(amount !== null && amount > 0 && amount <= customer.balance);

  async function pay() {
    const after = await api.payDebt(customer.id, amount!, method);
    shop.toast(after.balance ? `รับเงินแล้ว ${customer.name} ยังค้าง ${baht(after.balance)} บาท` : `${customer.name} จ่ายครบแล้ว`);
    onclose();
    // รับเงินบันทึกแล้ว โหลดรายชื่อใหม่ไม่ได้ต้องไม่ทำให้ดูเหมือนรับไม่สำเร็จ
    shop.reload().catch((e) => shop.toast(String(e), true));
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!valid || busy) return;
    if (method === "promptpay") {
      scanning = true;
      return;
    }
    busy = true;
    try {
      await pay();
    } catch (e) {
      error = String(e);
    }
    busy = false;
  }
</script>

{#if scanning}
  <QrDialog total={amount!} confirmLabel="เงินเข้าแล้ว บันทึก" onconfirm={pay} onclose={() => (scanning = false)} />
{:else}
  <Modal title="รับเงินจาก {customer.name}" width="25rem" {onclose}>
    <form onsubmit={submit}>
      <p class="flex items-baseline justify-between">
        <span class="text-muted-foreground">ค้างอยู่</span><span class="text-3xl font-bold">{baht(customer.balance)}</span>
      </p>
      <Label class="mb-2 mt-4" for="repay">รับมาครั้งนี้ (จ่ายบางส่วนได้)</Label>
      <NumberField id="repay" bind:value={amount} suffix="บาท" class="text-2xl font-semibold" data-autofocus />
      {#if amount !== null && amount > customer.balance}
        <p class="mt-1 text-sm text-destructive">มากกว่ายอดค้าง ใส่เฉพาะส่วนที่ตัดหนี้ แล้วทอนส่วนที่เหลือ</p>
      {:else if valid && amount! < customer.balance}
        <p class="mt-1 text-sm text-muted-foreground">จะเหลือค้างอีก {baht(customer.balance - amount!)} บาท</p>
      {/if}
      <div class="mt-4 flex gap-2" role="group" aria-label="วิธีจ่าย">
        <Toggle variant="outline" bind:pressed={() => method === "cash", () => (method = "cash")}>เงินสด</Toggle>
        <Toggle
          variant="outline"
          disabled={!canQr}
          title={canQr ? "" : "ใส่เบอร์พร้อมเพย์ในหน้าตั้งค่าก่อน"}
          bind:pressed={() => method === "promptpay", () => (method = "promptpay")}>พร้อมเพย์</Toggle
        >
      </div>
      {#if error}<p class="mt-4 rounded-lg bg-destructive/10 px-4 py-3 text-destructive" role="alert">{error}</p>{/if}
      <Button type="submit" size="lg" class="mt-6 w-full" disabled={!valid || busy}>
        {method === "promptpay" ? "แสดง QR" : "รับเงินแล้ว"}
      </Button>
    </form>
  </Modal>
{/if}

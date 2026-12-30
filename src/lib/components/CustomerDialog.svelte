<script lang="ts">
  import { api, type Customer } from "../api";
  import { shop } from "../store.svelte";
  import Modal from "./Modal.svelte";

  let {
    customer = null,
    onsaved,
    onclose,
  }: { customer?: Customer | null; onsaved?: (customer: Customer) => void; onclose: () => void } = $props();

  // svelte-ignore state_referenced_locally
  let name = $state(customer?.name ?? "");
  // svelte-ignore state_referenced_locally
  let phone = $state(customer?.phone ?? "");
  let error = $state("");
  let busy = $state(false);

  async function run(action: () => Promise<Customer | void>) {
    if (busy) return;
    busy = true;
    try {
      const saved = await action();
      await shop.reload();
      if (saved) onsaved?.(saved);
      onclose();
    } catch (e) {
      error = String(e);
    }
    busy = false;
  }

  function save(event: SubmitEvent) {
    event.preventDefault();
    void run(() => (customer ? api.updateCustomer(customer.id, name, phone) : api.createCustomer(name, phone)));
  }
</script>

<Modal title={customer ? "แก้รายชื่อ" : "เพิ่มรายชื่อ"} width="25rem" {onclose}>
  <form onsubmit={save}>
    <label class="label" for="c-name">ชื่อ</label>
    <input id="c-name" class="field" bind:value={name} placeholder="เช่น ลุงชัย ซอย 3" maxlength="60" autocomplete="off" data-autofocus />
    <label class="label mt-4" for="c-phone">เบอร์โทร (ไม่ใส่ก็ได้)</label>
    <input id="c-phone" class="field" bind:value={phone} maxlength="30" inputmode="tel" autocomplete="off" />
    {#if error}<p class="mt-4 rounded-lg bg-danger-soft px-4 py-3 text-danger" role="alert">{error}</p>{/if}
    <div class="mt-6 flex gap-3">
      {#if customer}
        <button
          type="button"
          class="btn btn-danger"
          disabled={busy || customer.balance !== 0}
          title={customer.balance ? "ยังมียอดค้างอยู่" : ""}
          onclick={() => run(() => api.removeCustomer(customer.id))}>เอาออกจากรายชื่อ</button
        >
      {/if}
      <button class="btn btn-primary flex-1" disabled={busy || !name.trim()}>บันทึก</button>
    </div>
  </form>
</Modal>

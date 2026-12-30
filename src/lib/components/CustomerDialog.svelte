<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { api, type Customer } from "../api";
  import { shop } from "../store.svelte";
  import Modal from "./Modal.svelte";
  import { only, phone as phoneNumber } from "../typing";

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
    <Label class="mb-2" for="c-name">ชื่อ</Label>
    <Input id="c-name" bind:value={name} placeholder="เช่น ลุงชัย ซอย 3" maxlength={60} autocomplete="off" data-autofocus />
    <Label class="mb-2 mt-4" for="c-phone">เบอร์โทร (ไม่ใส่ก็ได้)</Label>
    <Input id="c-phone" bind:value={phone} {@attach only(phoneNumber)} inputmode="tel" autocomplete="off" />
    {#if error}<p class="mt-4 rounded-lg bg-destructive/10 px-4 py-3 text-destructive" role="alert">{error}</p>{/if}
    <div class="mt-6 flex gap-3">
      {#if customer}
        <Button variant="destructive"
          disabled={busy || customer.balance !== 0}
          title={customer.balance ? "ยังมียอดค้างอยู่" : ""}
          onclick={() => run(() => api.removeCustomer(customer.id))}>เอาออกจากรายชื่อ</Button
        >
      {/if}
      <Button type="submit" class="flex-1" disabled={busy || !name.trim()}>บันทึก</Button>
    </div>
  </form>
</Modal>

<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Toggle } from "$lib/components/ui/toggle";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import * as Card from "$lib/components/ui/card";
  import * as Table from "$lib/components/ui/table";
  import { api, type Sale } from "../lib/api";
  import Icon from "../lib/components/Icon.svelte";
  import Modal from "../lib/components/Modal.svelte";
  import RangePicker from "../lib/components/RangePicker.svelte";
  import Receipt from "../lib/components/Receipt.svelte";
  import { baht, date, isoDay, time } from "../lib/format";
  import { shop } from "../lib/store.svelte";

  const reasons = ["กดผิด", "ลูกค้าคืนของ", "ลูกค้าเปลี่ยนใจ"];

  const paidWith = (sale: Sale) =>
    ({ cash: "เงินสด", promptpay: "พร้อมเพย์", credit: `เซ็นไว้ (${sale.customer_name})` })[sale.pay_method];

  let from = $state(isoDay());
  let to = $state(isoDay());
  let search = $state("");
  let sales = $state.raw<Sale[]>([]);
  let selected = $state.raw<Sale | null>(null);
  let voiding = $state(false);
  let reason = $state("");
  let error = $state("");
  let version = 0;

  async function load() {
    const mine = ++version;
    try {
      const rows = await api.sales(from, to, search);
      if (mine === version) sales = rows;
    } catch (e) {
      shop.toast(String(e), true);
    }
  }
  $effect(() => void load());

  async function open(sale: Sale) {
    try {
      selected = await api.sale(sale.id);
    } catch (e) {
      shop.toast(String(e), true);
    }
  }

  async function confirmVoid(event: SubmitEvent) {
    event.preventDefault();
    if (!selected) return;
    try {
      selected = await api.voidSale(selected.id, reason);
      voiding = false;
      shop.toast(`ยกเลิกบิล ${selected.receipt_no} และคืนสต็อกแล้ว`);
      await Promise.all([load(), shop.reload()]);
    } catch (e) {
      error = String(e);
    }
  }
</script>

<div class="flex h-full">
  <section class="flex min-w-0 flex-1 flex-col gap-4 p-5">
    <header class="flex items-center gap-3">
      <h1 class="mr-auto text-2xl font-semibold">บิล</h1>
      <Input class="w-60" bind:value={search} placeholder="ค้นหาเลขที่บิล" aria-label="ค้นหาเลขที่บิล" />
    </header>
    <RangePicker bind:from bind:to />
    <Card.Root class="gap-0 p-0 min-h-0 flex-1 overflow-auto">
      {#if sales.length === 0}
        <p class="mt-24 text-center text-muted-foreground">ไม่มีบิลในช่วงนี้</p>
      {:else}
        <Table.Root>
          <Table.Header>
            <Table.Row><Table.Head>เลขที่</Table.Head><Table.Head>วันที่</Table.Head><Table.Head>เวลา</Table.Head><Table.Head>รับด้วย</Table.Head><Table.Head class="text-right whitespace-nowrap">ยอดสุทธิ</Table.Head></Table.Row>
          </Table.Header>
          <Table.Body>
            {#each sales as sale (sale.id)}
              <Table.Row
                class="cursor-pointer hover:bg-muted {selected?.id === sale.id ? 'bg-accent!' : ''}"
                onclick={() => open(sale)}
              >
                <Table.Cell>
                  <button class={["font-medium", sale.voided_at && "text-muted-foreground line-through"]}>
                    {sale.receipt_no}
                  </button>
                </Table.Cell>
                <Table.Cell class="whitespace-nowrap text-muted-foreground">{date(sale.created_at)}</Table.Cell>
                <Table.Cell class="text-muted-foreground">{time(sale.created_at)}</Table.Cell>
                <Table.Cell>{sale.voided_at ? "ยกเลิกแล้ว" : paidWith(sale)}</Table.Cell>
                <Table.Cell
                  class={["text-right whitespace-nowrap font-semibold", sale.voided_at && "text-muted-foreground line-through"]}>{baht(sale.total)}</Table.Cell>
              </Table.Row>
            {/each}
          </Table.Body>
        </Table.Root>
        {#if sales.length === 1000}
          <p class="p-4 text-center text-muted-foreground">แสดง 1,000 บิลล่าสุด เลือกช่วงให้แคบลงเพื่อดูบิลที่เหลือ</p>
        {/if}
      {/if}
    </Card.Root>
  </section>

  <aside class="flex w-[23rem] shrink-0 flex-col border-l border-border bg-card" aria-label="รายละเอียดบิล">
    {#if selected && shop.settings}
      <div class="min-h-0 flex-1 overflow-y-auto bg-background p-5">
        <div class="mx-auto w-fit shadow-md">
          <Receipt sale={selected} settings={shop.settings} />
        </div>
        {#if selected.voided_at}
          <p class="mt-4 text-center text-muted-foreground">เหตุผลที่ยกเลิก: {selected.void_reason}</p>
        {/if}
      </div>
      <div class={["grid gap-3 border-t border-border p-5", !selected.voided_at && "grid-cols-2"]}>
        {#if !selected.voided_at}
          <Button variant="destructive"
            onclick={() => {
              reason = error = "";
              voiding = true;
            }}>ยกเลิกบิล</Button
          >
        {/if}
        <Button onclick={() => (shop.printing = selected)}>
          <Icon name="print" />พิมพ์ซ้ำ
        </Button>
      </div>
    {:else}
      <p class="m-auto text-muted-foreground">เลือกบิลเพื่อดูใบเสร็จ หรือคืนสินค้า</p>
    {/if}
  </aside>
</div>

{#if voiding && selected}
  <Modal title="ยกเลิกบิล {selected.receipt_no}" width="27rem" onclose={() => (voiding = false)}>
    <form onsubmit={confirmVoid}>
      <p>
        ยอด {baht(selected.total)} บาทจะไม่นับเป็นยอดขาย และสินค้าในบิลจะกลับเข้าสต็อก ยกเลิกแล้วย้อนกลับไม่ได้
        {#if selected.customer_name}ยอดค้างของ {selected.customer_name} จะลดลงเท่ากัน{/if}
      </p>
      <Label class="mb-2 mt-4" for="reason">เหตุผล</Label>
      <Input id="reason" bind:value={reason} data-autofocus autocomplete="off" />
      <div class="mt-2 flex flex-wrap gap-2">
        {#each reasons as text (text)}
          <Toggle variant="outline" bind:pressed={() => reason === text, () => (reason = text)}
            >{text}</Toggle
          >
        {/each}
      </div>
      {#if error}<p class="mt-4 rounded-lg bg-destructive/10 px-4 py-3 text-destructive" role="alert">{error}</p>{/if}
      <div class="mt-6 grid grid-cols-2 gap-3">
        <Button variant="outline" onclick={() => (voiding = false)}>เก็บบิลไว้</Button>
        <Button type="submit" variant="destructive" disabled={!reason.trim()}>ยกเลิกบิลนี้</Button>
      </div>
    </form>
  </Modal>
{/if}

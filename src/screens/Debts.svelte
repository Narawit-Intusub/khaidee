<script lang="ts">
  import { api, type Customer, type LedgerEntry, type Sale } from "../lib/api";
  import CustomerDialog from "../lib/components/CustomerDialog.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import Modal from "../lib/components/Modal.svelte";
  import Receipt from "../lib/components/Receipt.svelte";
  import RepayDialog from "../lib/components/RepayDialog.svelte";
  import { baht, date, dateTime } from "../lib/format";
  import { shop } from "../lib/store.svelte";

  let search = $state("");
  let owingOnly = $state(false);
  let selectedId = $state<number | null>(null);
  let entries = $state.raw<LedgerEntry[]>([]);
  let editing = $state.raw<Customer | "new" | null>(null);
  let repaying = $state(false);
  let viewing = $state.raw<Sale | null>(null);
  let undoing = $state.raw<LedgerEntry | null>(null);
  let version = 0;

  const owed = $derived(shop.customers.reduce((sum, c) => sum + Math.max(c.balance, 0), 0));
  const shown = $derived(
    shop.customers.filter(
      (c) =>
        (!owingOnly || c.balance > 0) &&
        (c.name.toLowerCase().includes(search.trim().toLowerCase()) || c.phone.includes(search.trim())),
    ),
  );
  const selected = $derived(shop.customers.find((c) => c.id === selectedId) ?? null);

  // ยอดเปลี่ยนเมื่อไร รายชื่อถูกโหลดใหม่ จึงโหลดประวัติตามไปด้วย
  $effect(() => {
    const mine = ++version;
    if (!selected) {
      entries = [];
      return;
    }
    api.ledger(selected.id).then(
      (rows) => {
        if (mine === version) entries = rows;
      },
      (e) => shop.toast(String(e), true),
    );
  });

  async function view(entry: LedgerEntry) {
    try {
      viewing = await api.sale(entry.id);
    } catch (e) {
      shop.toast(String(e), true);
    }
  }

  async function undo() {
    if (!undoing) return;
    try {
      await api.voidPayment(undoing.id);
      await shop.reload();
      shop.toast("ยกเลิกการรับเงินแล้ว");
    } catch (e) {
      shop.toast(String(e), true);
    }
    undoing = null;
  }
</script>

<div class="flex h-full">
  <section class="flex min-w-0 flex-1 flex-col gap-4 p-5">
    <header class="flex items-center gap-3">
      <h1 class="text-2xl font-semibold">ค้างจ่าย</h1>
      <button class="chip ml-2" aria-pressed={owingOnly} onclick={() => (owingOnly = !owingOnly)}>เฉพาะที่ค้าง</button>
      <input class="field ml-auto w-56" bind:value={search} placeholder="ค้นหาชื่อ เบอร์" aria-label="ค้นหาชื่อ เบอร์" />
      <button class="btn btn-primary" onclick={() => (editing = "new")}><Icon name="plus" />เพิ่มรายชื่อ</button>
    </header>
    <p class="text-muted">
      ค้างอยู่ <b class="text-ink">{shop.owingCount}</b> คน รวม <b class="text-ink">{baht(owed)}</b> บาท
    </p>
    <div class="panel min-h-0 flex-1 overflow-auto">
      {#if shown.length === 0}
        <div class="mt-24 px-6 text-center text-muted">
          {#if shop.customers.length === 0}
            <p class="text-lg font-semibold text-ink">ยังไม่มีใครเซ็นไว้</p>
            <p class="mt-1">ที่หน้าขาย กด "เซ็นไว้" แล้วเลือกชื่อ บิลจะมาอยู่ที่นี่</p>
          {:else}
            <p>ไม่มีรายชื่อที่ตรงกัน</p>
          {/if}
        </div>
      {:else}
        <table class="table">
          <thead><tr><th>ชื่อ</th><th>เบอร์โทร</th><th>เซ็นล่าสุด</th><th class="num">ยอดค้าง</th></tr></thead>
          <tbody>
            {#each shown as customer (customer.id)}
              <tr
                class={["cursor-pointer", customer.id === selectedId ? "bg-accent-soft" : "hover:bg-sunken"]}
                onclick={() => (selectedId = customer.id)}
              >
                <td><button class="text-left text-lg font-semibold">{customer.name}</button></td>
                <td class="text-muted">{customer.phone}</td>
                <td class="whitespace-nowrap text-muted">{customer.last_sale_at ? date(customer.last_sale_at) : ""}</td>
                <td class={["num text-lg font-bold", customer.balance > 0 ? "text-danger" : "text-muted"]}>
                  {baht(customer.balance)}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    </div>
  </section>

  <aside class="flex w-[24rem] shrink-0 flex-col border-l border-line bg-panel" aria-label="รายละเอียดคนที่ค้าง">
    {#if selected}
      <div class="border-b border-line p-5">
        <div class="flex items-start gap-2">
          <h2 class="mr-auto text-xl font-semibold wrap-anywhere">{selected.name}</h2>
          <button class="btn-icon" onclick={() => (editing = selected)} aria-label="แก้รายชื่อ" title="แก้รายชื่อ">
            <Icon name="edit" />
          </button>
        </div>
        <p class="mt-2 text-muted">{selected.balance < 0 ? "ร้านต้องคืนลูกค้า" : "ยังไม่จ่าย"} (บาท)</p>
        <p class={["text-5xl leading-tight font-bold", selected.balance > 0 && "text-danger"]}>
          {baht(Math.abs(selected.balance))}
        </p>
        <button
          class="btn btn-primary mt-4 min-h-14 w-full text-lg"
          disabled={selected.balance <= 0}
          onclick={() => (repaying = true)}>รับเงิน</button
        >
      </div>
      <ul class="min-h-0 flex-1 divide-y divide-line overflow-y-auto">
        {#each entries as entry (`${entry.kind}${entry.id}`)}
          <li class="flex items-center gap-3 px-5 py-3">
            {#if entry.kind === "sale"}
              <button class="min-w-0 flex-1 text-left" title="ดูว่าซื้ออะไร" onclick={() => view(entry)}>
                <span class="block font-medium underline decoration-dotted underline-offset-4">บิล {entry.receipt_no}</span>
                <span class="block text-sm text-muted">{dateTime(entry.created_at)}</span>
              </button>
              <span class="text-right">
                <span class="block font-semibold">{baht(entry.amount)}</span>
                <span class={["block text-sm", entry.due ? "text-danger" : "text-muted"]}>
                  {entry.due === 0
                    ? "จ่ายแล้ว"
                    : entry.due === entry.amount
                      ? "ยังไม่จ่าย"
                      : `เหลือ ${baht(entry.due)}`}
                </span>
              </span>
            {:else}
              <span class="min-w-0 flex-1">
                <span class="block font-medium">จ่าย{entry.method === "cash" ? "เงินสด" : "พร้อมเพย์"}</span>
                <span class="block text-sm text-muted">{dateTime(entry.created_at)}</span>
              </span>
              <span class="font-semibold">−{baht(entry.amount)}</span>
              <button class="btn-icon -mr-2" onclick={() => (undoing = entry)} aria-label="ยกเลิกการรับเงิน" title="ยกเลิกการรับเงิน">
                <Icon name="close" size={18} />
              </button>
            {/if}
          </li>
        {:else}
          <li class="px-5 py-10 text-center text-muted">ยังไม่มีบิลที่เซ็นไว้</li>
        {/each}
      </ul>
    {:else}
      <p class="m-auto px-6 text-center text-muted">เลือกชื่อเพื่อดูบิลที่ค้าง และรับเงิน</p>
    {/if}
  </aside>
</div>

{#if editing}
  <CustomerDialog
    customer={editing === "new" ? null : editing}
    onsaved={(c) => (selectedId = c.id)}
    onclose={() => (editing = null)}
  />
{/if}
{#if repaying && selected}<RepayDialog customer={selected} onclose={() => (repaying = false)} />{/if}
{#if viewing && shop.settings}
  <Modal title="บิล {viewing.receipt_no}" width="25rem" onclose={() => (viewing = null)}>
    <div class="flex justify-center rounded-lg bg-bg p-4"><Receipt sale={viewing} settings={shop.settings} /></div>
    <button class="btn mt-4 w-full" onclick={() => (shop.printing = viewing)}><Icon name="print" />พิมพ์</button>
  </Modal>
{/if}
{#if undoing}
  <Modal title="ยกเลิกการรับเงิน" width="25rem" onclose={() => (undoing = null)}>
    <p>เงิน {baht(undoing.amount)} บาทที่รับไว้เมื่อ {dateTime(undoing.created_at)} จะกลับไปเป็นยอดค้าง</p>
    <div class="mt-6 grid grid-cols-2 gap-3">
      <button class="btn" onclick={() => (undoing = null)}>เก็บไว้</button>
      <button class="btn btn-danger" onclick={undo}>ยกเลิกรายการนี้</button>
    </div>
  </Modal>
{/if}

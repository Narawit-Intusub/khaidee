<script lang="ts">
  import { api, type Product } from "../api";
  import { baht, qty } from "../format";
  import { shop } from "../store.svelte";
  import Modal from "./Modal.svelte";
  import NumberField from "./NumberField.svelte";

  let {
    product,
    mode,
    onclose,
    ondone,
  }: { product: Product; mode: "receive" | "adjust"; onclose: () => void; ondone: () => void } = $props();

  const reasons = ["นับสต็อก", "ของเสีย", "ของหาย", "ใช้เองในร้าน"];
  let amount = $state<number | null>(null);
  // svelte-ignore state_referenced_locally
  let cost = $state<number | null>(product.cost);
  let note = $state("");
  let error = $state("");
  let busy = $state(false);

  const difference = $derived(amount === null ? null : amount - product.stock);

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (busy) return;
    if (amount === null || cost === null) {
      error = "กรุณาใส่ตัวเลขให้ครบ";
      return;
    }
    busy = true;
    try {
      const after =
        mode === "receive"
          ? await api.receiveStock(product.id, amount, cost, note)
          : await api.adjustStock(product.id, amount, note);
      await shop.reload();
      shop.toast(`${product.name} เหลือ ${qty(after.stock)} ${product.unit}`);
      ondone();
      onclose();
    } catch (e) {
      error = String(e);
    }
    busy = false;
  }
</script>

<Modal title={mode === "receive" ? "รับของเข้า" : "ปรับยอดให้ตรงของจริง"} width="28rem" {onclose}>
  <form onsubmit={save}>
    <div class="rounded-xl bg-sunken px-4 py-3">
      <div class="font-semibold">{product.name}</div>
      <div class="text-muted">
        ในระบบมี {qty(product.stock)} {product.unit}, ทุนเฉลี่ย {baht(product.cost)} บาท
      </div>
    </div>
    <div class={["mt-4 grid gap-4", mode === "receive" && "grid-cols-2"]}>
      <div>
        <label class="label" for="s-amount">{mode === "receive" ? "รับเข้ากี่" : "นับได้จริงกี่"}{product.unit}</label>
        <NumberField
          id="s-amount"
          bind:value={amount}
          digits={3}
          suffix={product.unit}
          class="text-xl font-semibold"
          data-autofocus
        />
      </div>
      {#if mode === "receive"}
        <div>
          <label class="label" for="s-cost">ทุนต่อ{product.unit} ล็อตนี้</label>
          <NumberField id="s-cost" bind:value={cost} suffix="บาท" class="text-xl" />
        </div>
      {/if}
    </div>
    <div class="mt-4">
      <label class="label" for="s-note">{mode === "receive" ? "หมายเหตุ (ไม่ใส่ก็ได้)" : "เหตุผล"}</label>
      <input
        id="s-note"
        class="field"
        bind:value={note}
        placeholder={mode === "receive" ? "เช่น ชื่อร้านส่ง เลขที่บิล" : ""}
        autocomplete="off"
      />
      {#if mode === "adjust"}
        <div class="mt-2 flex flex-wrap gap-2">
          {#each reasons as reason (reason)}
            <button type="button" class="chip" aria-pressed={note === reason} onclick={() => (note = reason)}
              >{reason}</button
            >
          {/each}
        </div>
      {/if}
    </div>
    {#if mode === "adjust" && difference}
      <p class={["mt-4", difference < 0 ? "text-danger" : "text-accent"]}>
        {difference > 0 ? "เพิ่มขึ้น" : "ลดลง"}
        {qty(Math.abs(difference))}
        {product.unit}
      </p>
    {/if}
    {#if error}<p class="mt-4 rounded-lg bg-danger-soft px-4 py-3 text-danger" role="alert">{error}</p>{/if}
    <button class="btn btn-primary mt-5 w-full" disabled={busy}>บันทึก</button>
  </form>
</Modal>

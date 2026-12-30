<script lang="ts">
  import { api, type Product } from "../api";
  import { shop } from "../store.svelte";
  import Modal from "./Modal.svelte";
  import NumberField from "./NumberField.svelte";

  let {
    product = null,
    barcode = "",
    onclose,
    onsaved,
  }: {
    product?: Product | null;
    barcode?: string;
    onclose: () => void;
    onsaved?: (product: Product) => void;
  } = $props();

  // svelte-ignore state_referenced_locally
  let form = $state({
    barcode: product?.barcode ?? barcode,
    name: product?.name ?? "",
    category: product?.category ?? "",
    unit: product?.unit ?? "ชิ้น",
    cost: (product?.cost ?? null) as number | null,
    price: (product?.price ?? null) as number | null,
    low_stock: (product?.low_stock ?? 0) as number | null,
    fractional: product?.fractional ?? false,
  });
  let initialStock = $state<number | null>(0);
  let error = $state("");
  let busy = $state(false);

  const units = ["ชิ้น", "ขวด", "กระป๋อง", "ซอง", "ถุง", "กล่อง", "แพ็ก", "ก้อน", "กก."];
  const belowCost = $derived(form.cost !== null && form.price !== null && form.price < form.cost);

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (busy) return;
    if (form.cost === null || form.price === null || form.low_stock === null || initialStock === null) {
      error = "กรุณาใส่ตัวเลขให้ครบทุกช่อง";
      return;
    }
    const input = { ...form, cost: form.cost, price: form.price, low_stock: form.low_stock };
    busy = true;
    try {
      const saved = product
        ? await api.updateProduct(product.id, input)
        : await api.createProduct(input, initialStock);
      await shop.reload();
      onsaved?.(saved);
      shop.toast(product ? "บันทึกแล้ว" : `เพิ่ม "${form.name.trim()}" แล้ว`);
      onclose();
    } catch (e) {
      error = String(e);
    }
    busy = false;
  }

  async function toggleActive() {
    if (!product) return;
    try {
      await api.setProductActive(product.id, !product.active);
      await shop.reload();
      shop.toast(product.active ? "เลิกขายสินค้านี้แล้ว" : "กลับมาขายแล้ว");
      onclose();
    } catch (e) {
      error = String(e);
    }
  }
</script>

<Modal
  title={product ? "แก้ไขสินค้า" : "เพิ่มสินค้า"}
  width="42rem"
  {onclose}
  onscan={(code) => (form.barcode = code)}
>
  <form onsubmit={save}>
    <div class="grid grid-cols-6 gap-x-4 gap-y-4">
      <div class="col-span-6">
        <label class="label" for="p-name">ชื่อสินค้า</label>
        <input id="p-name" class="field text-lg" bind:value={form.name} data-autofocus autocomplete="off" />
      </div>
      <div class="col-span-3">
        <label class="label" for="p-barcode">บาร์โค้ด (ไม่มีก็ได้)</label>
        <input
          id="p-barcode"
          class="field"
          bind:value={form.barcode}
          placeholder="ยิงบาร์โค้ดหรือพิมพ์"
          autocomplete="off"
        />
      </div>
      <div class="col-span-3">
        <label class="label" for="p-category">หมวด</label>
        <input
          id="p-category"
          class="field"
          bind:value={form.category}
          list="categories"
          placeholder="เลือกหรือพิมพ์หมวดใหม่"
          autocomplete="off"
        />
        <datalist id="categories">
          {#each shop.categories as category (category)}<option value={category}></option>{/each}
        </datalist>
      </div>
      <div class="col-span-2">
        <label class="label" for="p-cost">ราคาทุน</label>
        <NumberField id="p-cost" bind:value={form.cost} suffix="บาท" />
      </div>
      <div class="col-span-2">
        <label class="label" for="p-price">ราคาขาย</label>
        <NumberField id="p-price" bind:value={form.price} suffix="บาท" />
      </div>
      <div class="col-span-2">
        <label class="label" for="p-unit">หน่วยนับ</label>
        <input id="p-unit" class="field" bind:value={form.unit} list="units" autocomplete="off" />
        <datalist id="units">
          {#each units as unit (unit)}<option value={unit}></option>{/each}
        </datalist>
      </div>
      {#if !product}
        <div class="col-span-3">
          <label class="label" for="p-stock">มีของอยู่ตอนนี้</label>
          <NumberField id="p-stock" bind:value={initialStock} digits={3} suffix={form.unit} />
        </div>
      {/if}
      <div class="col-span-3">
        <label class="label" for="p-low">เตือนเมื่อเหลือไม่เกิน</label>
        <NumberField id="p-low" bind:value={form.low_stock} digits={3} suffix={form.unit} />
      </div>
      <label class="col-span-6 flex items-center gap-3">
        <input type="checkbox" class="size-5 accent-accent" bind:checked={form.fractional} />
        ขายเป็นเศษส่วนได้ เช่น ของชั่งกิโล 0.75 กก.
      </label>
    </div>

    {#if belowCost}
      <p class="mt-4 rounded-lg bg-warn-soft px-4 py-3 text-warn">ราคาขายต่ำกว่าทุน</p>
    {/if}
    {#if shop.settings?.vat_mode !== "none"}
      <p class="hint">ร้านจด VAT ให้ใส่ราคาทุนแบบไม่รวม VAT กำไรในรายงานจึงจะถูกต้อง</p>
    {/if}
    {#if error}<p class="mt-4 rounded-lg bg-danger-soft px-4 py-3 text-danger" role="alert">{error}</p>{/if}

    <div class="mt-6 flex justify-between gap-3">
      {#if product}
        <button type="button" class={["btn", product.active && "btn-danger"]} onclick={toggleActive}>
          {product.active ? "เลิกขาย" : "กลับมาขาย"}
        </button>
      {:else}<span></span>{/if}
      <div class="flex gap-3">
        <button type="button" class="btn" onclick={onclose}>ปิด</button>
        <button class="btn btn-primary min-w-32" disabled={busy}>บันทึก</button>
      </div>
    </div>
  </form>
</Modal>

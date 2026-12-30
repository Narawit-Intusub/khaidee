<script lang="ts">
  import { api, type Product } from "../api";
  import { baht, qty } from "../format";
  import { shop } from "../store.svelte";
  import Modal from "./Modal.svelte";
  import NumberField from "./NumberField.svelte";
  import PackAmount from "./PackAmount.svelte";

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
  // svelte-ignore state_referenced_locally
  let hasPack = $state(!!product?.pack);
  // svelte-ignore state_referenced_locally
  let pack = $state({
    unit: product?.pack?.unit ?? "กล่อง",
    size: (product?.pack?.size ?? null) as number | null,
    price: (product?.pack?.price ?? null) as number | null,
    barcode: product?.pack?.barcode ?? "",
  });
  /** ทุนต่อกล่องที่พิมพ์ ใช้คิดทุนต่อชิ้นให้ ไม่ได้เก็บไว้ */
  let packCost = $state<number | null>(null);
  let initialStock = $state<number | null>(0);
  let error = $state("");
  let busy = $state(false);

  const units = ["ชิ้น", "ขวด", "กระป๋อง", "ซอง", "ถุง", "กล่อง", "แพ็ก", "ก้อน", "กก."];
  const packUnits = ["กล่อง", "แพ็ก", "ลัง", "โหล", "ถาด", "กระสอบ"];
  const unitName = $derived(form.unit.trim() || "ชิ้น");
  const packName = $derived(pack.unit.trim() || "กล่อง");
  const fullPackCost = $derived(packCost ?? (form.cost !== null && pack.size ? form.cost * pack.size : null));

  /** กำไรต่อหน่วย คิดแบบเดียวกับรายงาน: ถ้าราคาขายรวม VAT 7% ไว้แล้ว ต้องหัก VAT ออกก่อน */
  function profitOf(price: number | null, cost: number | null) {
    if (price === null || cost === null) return null;
    const vat = shop.settings?.vat_mode === "included" ? Math.round((price * 700) / 10700) : 0;
    return price - vat - cost;
  }

  function spreadPackCost() {
    if (packCost !== null && pack.size) form.cost = Math.round(packCost / pack.size);
  }

  function scanned(code: string) {
    if (document.activeElement?.id === "p-pack-barcode") pack.barcode = code;
    else form.barcode = code;
  }

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (busy) return;
    if (form.cost === null || form.price === null || form.low_stock === null || initialStock === null) {
      error = "กรุณาใส่ตัวเลขให้ครบทุกช่อง";
      return;
    }
    if (hasPack && pack.size === null) {
      error = `กรุณาใส่ว่า 1 ${packName}มีกี่${unitName}`;
      return;
    }
    // ช่องราคากล่องเว้นว่างได้ จึงต้องแยกจากการพิมพ์ผิด
    if ((event.currentTarget as HTMLFormElement).querySelector('[aria-invalid="true"]')) {
      error = "มีช่องที่ใส่ตัวเลขไม่ถูกต้อง";
      return;
    }
    const input = {
      ...form,
      cost: form.cost,
      price: form.price,
      low_stock: form.low_stock,
      pack: hasPack ? { ...pack, size: pack.size! } : null,
    };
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

{#snippet margin(id: string, unit: string, price: number | null, cost: number | null, empty: string)}
  {const profit = $derived(profitOf(price, cost))}
  {const percent = $derived(profit && cost ? (Math.abs(profit) / cost) * 100 : null)}
  <p
    {id}
    aria-live="polite"
    class={[
      "col-span-6 flex min-h-13 flex-wrap items-baseline gap-x-3 rounded-lg px-4 py-3",
      !profit ? "bg-sunken text-muted" : profit < 0 ? "bg-danger-soft text-danger" : "bg-accent-soft text-accent",
    ]}
  >
    {#if profit === null}
      {empty}
    {:else if profit === 0}
      เท่าทุน ไม่มีกำไร
    {:else}
      <span>{profit < 0 ? "ขาดทุน" : "กำไร"}{unit}ละ</span>
      <b class="text-xl">{baht(Math.abs(profit))} บาท</b>
      {#if percent !== null}<span>({percent.toFixed(percent < 10 ? 1 : 0)}% ของทุน)</span>{/if}
    {/if}
    {#if profit !== null && shop.settings?.vat_mode === "included"}<span class="text-sm">หัก VAT 7% แล้ว</span>{/if}
  </p>
{/snippet}

<Modal
  title={product ? "แก้ไขสินค้า" : "เพิ่มสินค้า"}
  width="42rem"
  {onclose}
  onscan={scanned}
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
        <label class="label" for="p-cost">ราคาทุน{hasPack ? `ต่อ${unitName}` : ""}</label>
        <NumberField id="p-cost" bind:value={form.cost} suffix="บาท" onvalue={() => (packCost = null)} />
      </div>
      <div class="col-span-2">
        <label class="label" for="p-price">ราคาขาย{hasPack ? `ต่อ${unitName}` : ""}</label>
        <NumberField id="p-price" bind:value={form.price} suffix="บาท" />
      </div>
      <div class="col-span-2">
        <label class="label" for="p-unit">หน่วยนับ</label>
        <input id="p-unit" class="field" bind:value={form.unit} list="units" autocomplete="off" />
        <datalist id="units">
          {#each units as unit (unit)}<option value={unit}></option>{/each}
        </datalist>
      </div>
      {@render margin("p-profit", unitName, form.price, form.cost, "ใส่ราคาทุนและราคาขาย แล้วจะบอกว่ากำไรหรือขาดทุนเท่าไร")}
      <label class="col-span-6 flex items-center gap-3">
        <input
          id="p-has-pack"
          type="checkbox"
          class="size-5 accent-accent"
          bind:checked={hasPack}
          onchange={() => (packCost = null)}
        />
        ซื้อเข้าหรือขายเป็นกล่อง แพ็ก ลัง
      </label>
      {#if hasPack}
        <div class="col-span-6 grid grid-cols-6 gap-4 rounded-xl border border-line p-4">
          <div class="col-span-2">
            <label class="label" for="p-pack-unit">เรียกว่า</label>
            <input id="p-pack-unit" class="field" bind:value={pack.unit} list="pack-units" autocomplete="off" />
            <datalist id="pack-units">
              {#each packUnits as unit (unit)}<option value={unit}></option>{/each}
            </datalist>
          </div>
          <div class="col-span-2">
            <label class="label" for="p-pack-size">1 {packName}มีกี่{unitName}</label>
            <NumberField id="p-pack-size" bind:value={pack.size} digits={0} suffix={unitName} onvalue={spreadPackCost} />
          </div>
          <div class="col-span-2">
            {#if product}
              <span class="label">ทุนต่อ{packName}</span>
              <p class="flex min-h-11 items-center justify-end px-3 text-muted">
                {fullPackCost === null ? "-" : `${baht(fullPackCost)} บาท`}
              </p>
            {:else}
              <label class="label" for="p-pack-cost">ซื้อมา{packName}ละ</label>
              <NumberField id="p-pack-cost" bind:value={packCost} suffix="บาท" onvalue={spreadPackCost} />
            {/if}
          </div>
          <div class="col-span-3">
            <label class="label" for="p-pack-price">ราคาขายต่อ{packName}</label>
            <NumberField id="p-pack-price" bind:value={pack.price} suffix="บาท" placeholder="ไม่ใส่ = ไม่ขายยก{packName}" />
          </div>
          <div class="col-span-3">
            <label class="label" for="p-pack-barcode">บาร์โค้ดของ{packName} (ไม่มีก็ได้)</label>
            <input
              id="p-pack-barcode"
              class="field"
              bind:value={pack.barcode}
              placeholder="คลิกช่องนี้แล้วยิง"
              autocomplete="off"
            />
          </div>
          {#if pack.price !== null}
            {@render margin("p-pack-profit", packName, pack.price, fullPackCost, `ใส่จำนวน${unitName}และราคาทุน แล้วจะบอกกำไรต่อ${packName}`)}
          {/if}
        </div>
      {/if}
      {#if !product}
        <div class="col-span-3">
          <label class="label" for="p-stock">มีของอยู่ตอนนี้</label>
          {#if hasPack}
            <PackAmount id="p-stock" bind:value={initialStock} size={pack.size} packUnit={packName} unit={unitName} />
            {#if initialStock}<p class="hint">รวม {qty(initialStock)} {unitName}</p>{/if}
          {:else}
            <NumberField id="p-stock" bind:value={initialStock} digits={3} suffix={form.unit} />
          {/if}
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

    {#if shop.settings?.vat_mode !== "none"}
      <p class="hint">ร้านจด VAT ให้ใส่ราคาทุนแบบไม่รวม VAT กำไรในรายงานจึงจะถูกต้อง</p>
    {/if}
    <!-- ฟอร์มยาวได้ ปุ่มบันทึกและข้อความผิดพลาดต้องเห็นเสมอ -->
    <div class="sticky bottom-0 -mx-6 mt-5 -mb-6 border-t border-line bg-panel px-6 py-4">
    {#if error}<p class="mb-3 rounded-lg bg-danger-soft px-4 py-3 text-danger" role="alert">{error}</p>{/if}
    <div class="flex justify-between gap-3">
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
    </div>
  </form>
</Modal>

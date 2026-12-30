<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Toggle } from "$lib/components/ui/toggle";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { api, type Product } from "../api";
  import { baht, qty } from "../format";
  import { packCostOf, pieceCostOf, piecesIn } from "../pack";
  import { inPacks, shop } from "../store.svelte";
  import Modal from "./Modal.svelte";
  import NumberField from "./NumberField.svelte";
  import PackAmount from "./PackAmount.svelte";

  let {
    product,
    mode,
    pack: startAsPack = true,
    onclose,
    ondone,
  }: { product: Product; mode: "receive" | "adjust"; pack?: boolean; onclose: () => void; ondone: () => void } = $props();

  const reasons = ["นับสต็อก", "ของเสีย", "ของหาย", "ใช้เองในร้าน"];
  let amount = $state<number | null>(null);
  /** รับเข้าเป็นกล่อง จำนวนและทุนในฟอร์มจึงเป็นต่อกล่อง */
  // svelte-ignore state_referenced_locally
  let asPack = $state(mode === "receive" && product.pack !== null && startAsPack);
  const pack = $derived(asPack ? product.pack : null);
  const unit = $derived(pack?.unit ?? product.unit);
  // svelte-ignore state_referenced_locally
  let cost = $state<number | null>(packCostOf(product.cost, pack?.size ?? 1));
  let note = $state("");
  let error = $state("");
  let busy = $state(false);

  const difference = $derived(amount === null ? null : amount - product.stock);

  function receiveAs(next: boolean) {
    if (next === asPack || !product.pack) return;
    asPack = next;
    if (cost !== null) cost = (next ? packCostOf : pieceCostOf)(cost, product.pack.size);
  }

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
          ? await api.receiveStock(product.id, amount, cost, asPack, note)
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
    <div class="rounded-xl bg-muted px-4 py-3">
      <div class="font-semibold">{product.name}</div>
      <div class="text-muted-foreground">
        ในระบบมี {qty(product.stock)} {product.unit}{inPacks(product) && ` (${inPacks(product)})`}, ทุนเฉลี่ย {baht(product.cost)} บาท
      </div>
    </div>
    {#if mode === "receive" && product.pack}
      <div class="mt-4 flex gap-2" role="group" aria-label="รับเข้าเป็น">
        <Toggle variant="outline" bind:pressed={() => asPack, () => receiveAs(true)}>
          {product.pack.unit} ({product.pack.size} {product.unit})
        </Toggle>
        <Toggle variant="outline" bind:pressed={() => !asPack, () => receiveAs(false)}>{product.unit}</Toggle>
      </div>
    {/if}
    <div class={["mt-4 grid gap-4", mode === "receive" && "grid-cols-2"]}>
      <div>
        <Label class="mb-2" for="s-amount">{mode === "receive" ? "รับเข้ากี่" : "นับได้จริงกี่"}{mode === "adjust" && product.pack ? product.pack.unit : unit}</Label>
        {#if mode === "adjust" && product.pack}
          <PackAmount
            id="s-amount"
            bind:value={amount}
            size={product.pack.size}
            packUnit={product.pack.unit}
            unit={product.unit}
            autofocus
          />
        {:else}
          <NumberField
            id="s-amount"
            bind:value={amount}
            digits={3}
            suffix={unit}
            class="text-xl font-semibold"
            data-autofocus
          />
        {/if}
      </div>
      {#if mode === "receive"}
        <div>
          <Label class="mb-2" for="s-cost">ทุนต่อ{unit} ล็อตนี้</Label>
          <NumberField id="s-cost" bind:value={cost} suffix="บาท" class="text-xl" />
        </div>
      {/if}
    </div>
    {#if pack && amount && cost !== null}
      <p class="mt-3 rounded-lg bg-accent px-4 py-2.5 text-primary" aria-live="polite">
        เข้าสต็อก <b>{qty(piecesIn(amount, pack.size))} {product.unit}</b> ทุน{product.unit}ละ
        <b>{baht(pieceCostOf(cost, pack.size))} บาท</b>
      </p>
    {/if}
    <div class="mt-4">
      <Label class="mb-2" for="s-note">{mode === "receive" ? "หมายเหตุ (ไม่ใส่ก็ได้)" : "เหตุผล"}</Label>
      <Input
        id="s-note"
        bind:value={note}
        placeholder={mode === "receive" ? "เช่น ชื่อร้านส่ง เลขที่บิล" : ""}
        autocomplete="off"
      />
      {#if mode === "adjust"}
        <div class="mt-2 flex flex-wrap gap-2">
          {#each reasons as reason (reason)}
            <Toggle variant="outline" bind:pressed={() => note === reason, () => (note = reason)}
              >{reason}</Toggle
            >
          {/each}
        </div>
      {/if}
    </div>
    {#if mode === "adjust" && difference}
      <p class={["mt-4", difference < 0 ? "text-destructive" : "text-primary"]}>
        {difference > 0 ? "เพิ่มขึ้น" : "ลดลง"}
        {qty(Math.abs(difference))}
        {product.unit}
      </p>
    {/if}
    {#if error}<p class="mt-4 rounded-lg bg-destructive/10 px-4 py-3 text-destructive" role="alert">{error}</p>{/if}
    <Button type="submit" class="mt-5 w-full" disabled={busy}>บันทึก</Button>
  </form>
</Modal>

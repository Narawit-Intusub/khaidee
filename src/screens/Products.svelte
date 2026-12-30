<script lang="ts">
  import type { Product } from "../lib/api";
  import Icon from "../lib/components/Icon.svelte";
  import ProductDialog from "../lib/components/ProductDialog.svelte";
  import { baht, qty } from "../lib/format";
  import { onScan } from "../lib/scanner";
  import { inPacks, isLow, shop } from "../lib/store.svelte";

  let search = $state("");
  let showInactive = $state(false);
  let editing = $state.raw<{ product: Product | null; barcode: string } | null>(null);

  const text = $derived(search.trim().toLowerCase());
  const inactiveCount = $derived(shop.products.length - shop.active.length);
  const found = $derived(
    shop.products.filter(
      (p) =>
        p.active !== showInactive &&
        (p.name.toLowerCase().includes(text) ||
          p.barcode?.includes(text) ||
          p.pack?.barcode?.includes(text) ||
          p.category?.toLowerCase().includes(text)),
    ),
  );

  $effect(() => onScan((code) => (editing = { product: shop.byBarcode(code)?.product ?? null, barcode: code })));
</script>

<div class="flex h-full flex-col gap-4 p-5">
  <header class="flex items-center gap-3">
    <h1 class="mr-auto text-2xl font-semibold">สินค้า</h1>
    {#if inactiveCount || showInactive}
      <button class="chip" aria-pressed={showInactive} onclick={() => (showInactive = !showInactive)}>
        เลิกขายแล้ว {inactiveCount}
      </button>
    {/if}
    <input class="field w-72" bind:value={search} placeholder="ค้นหาชื่อ บาร์โค้ด หมวด" aria-label="ค้นหาสินค้า" />
    <button class="btn btn-primary" onclick={() => (editing = { product: null, barcode: "" })}>
      <Icon name="plus" />เพิ่มสินค้า
    </button>
  </header>

  <div class="panel min-h-0 flex-1 overflow-auto">
    {#if found.length === 0}
      <p class="mt-24 text-center text-muted">
        {shop.products.length ? "ไม่พบสินค้าที่ค้นหา" : 'กด "เพิ่มสินค้า" หรือยิงบาร์โค้ดของชิ้นแรกได้เลย'}
      </p>
    {:else}
      <table class="table">
        <thead>
          <tr>
            <th>ชื่อสินค้า</th><th>หมวด</th><th>บาร์โค้ด</th>
            <th class="num">ทุน</th><th class="num">ราคาขาย</th><th class="num">คงเหลือ</th><th></th>
          </tr>
        </thead>
        <tbody>
          {#each found as product (product.id)}
            <tr class="cursor-pointer hover:bg-sunken" onclick={() => (editing = { product, barcode: "" })}>
              <td class="font-medium">{product.name}</td>
              <td class="whitespace-nowrap text-muted">{product.category ?? ""}</td>
              <td class="text-muted">{product.barcode ?? ""}</td>
              <td class="num text-muted">{baht(product.cost)}</td>
              <td class="num font-semibold">
                {baht(product.price)}
                {#if product.pack?.price}
                  <span class="block text-sm font-normal text-muted">{product.pack.unit}ละ {baht(product.pack.price)}</span>
                {/if}
              </td>
              <td class={["num", isLow(product) && "text-warn"]}>
                {qty(product.stock)} {product.unit}
                {#if inPacks(product)}<span class="block text-sm text-muted">{inPacks(product)}</span>{/if}
              </td>
              <td class="w-px py-1!">
                <button class="btn-icon" aria-label="แก้ไข {product.name}"><Icon name="edit" size={19} /></button>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
  </div>
</div>

{#if editing}
  <ProductDialog {...editing} onclose={() => (editing = null)} />
{/if}

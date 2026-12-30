<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Toggle } from "$lib/components/ui/toggle";
  import { Input } from "$lib/components/ui/input";
  import * as Card from "$lib/components/ui/card";
  import * as Table from "$lib/components/ui/table";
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
      <Toggle variant="outline" bind:pressed={() => showInactive, () => (showInactive = !showInactive)}>
        เลิกขายแล้ว {inactiveCount}
      </Toggle>
    {/if}
    <Input class="w-72" bind:value={search} placeholder="ค้นหาชื่อ บาร์โค้ด หมวด" aria-label="ค้นหาสินค้า" />
    <Button onclick={() => (editing = { product: null, barcode: "" })}>
      <Icon name="plus" />เพิ่มสินค้า
    </Button>
  </header>

  <Card.Root class="gap-0 p-0 min-h-0 flex-1 overflow-auto">
    {#if found.length === 0}
      <p class="mt-24 text-center text-muted-foreground">
        {shop.products.length ? "ไม่พบสินค้าที่ค้นหา" : 'กด "เพิ่มสินค้า" หรือยิงบาร์โค้ดของชิ้นแรกได้เลย'}
      </p>
    {:else}
      <Table.Root>
        <Table.Header>
          <Table.Row>
            <Table.Head>ชื่อสินค้า</Table.Head><Table.Head>หมวด</Table.Head><Table.Head>บาร์โค้ด</Table.Head>
            <Table.Head class="text-right whitespace-nowrap">ทุน</Table.Head><Table.Head class="text-right whitespace-nowrap">ราคาขาย</Table.Head><Table.Head class="text-right whitespace-nowrap">คงเหลือ</Table.Head><Table.Head></Table.Head>
          </Table.Row>
        </Table.Header>
        <Table.Body>
          {#each found as product (product.id)}
            <Table.Row class="cursor-pointer hover:bg-muted" onclick={() => (editing = { product, barcode: "" })}>
              <Table.Cell class="font-medium">{product.name}</Table.Cell>
              <Table.Cell class="whitespace-nowrap text-muted-foreground">{product.category ?? ""}</Table.Cell>
              <Table.Cell class="text-muted-foreground">{product.barcode ?? ""}</Table.Cell>
              <Table.Cell class="text-right whitespace-nowrap text-muted-foreground">{baht(product.cost)}</Table.Cell>
              <Table.Cell class="text-right whitespace-nowrap font-semibold">
                {baht(product.price)}
                {#if product.pack?.price}
                  <span class="block text-sm font-normal text-muted-foreground">{product.pack.unit}ละ {baht(product.pack.price)}</span>
                {/if}
              </Table.Cell>
              <Table.Cell class={["text-right whitespace-nowrap", isLow(product) && "text-warning"]}>
                {qty(product.stock)} {product.unit}
                {#if inPacks(product)}<span class="block text-sm text-muted-foreground">{inPacks(product)}</span>{/if}
              </Table.Cell>
              <Table.Cell class="w-px py-1!">
                <Button variant="ghost" size="icon" aria-label="แก้ไข {product.name}"><Icon name="edit" size={19} /></Button>
              </Table.Cell>
            </Table.Row>
          {/each}
        </Table.Body>
      </Table.Root>
    {/if}
  </Card.Root>
</div>

{#if editing}
  <ProductDialog {...editing} onclose={() => (editing = null)} />
{/if}

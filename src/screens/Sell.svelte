<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { Kbd } from "$lib/components/ui/kbd";
  import { Toggle } from "$lib/components/ui/toggle";
  import * as Card from "$lib/components/ui/card";
  import * as Table from "$lib/components/ui/table";
  import { tick } from "svelte";
  import { api, type Product } from "../lib/api";
  import { beepBad, beepOk } from "../lib/beep";
  import AmountDialog from "../lib/components/AmountDialog.svelte";
  import CustomerPicker from "../lib/components/CustomerPicker.svelte";
  import Icon from "../lib/components/Icon.svelte";
  import OpenItemDialog from "../lib/components/OpenItemDialog.svelte";
  import NumberField from "../lib/components/NumberField.svelte";
  import ProductDialog from "../lib/components/ProductDialog.svelte";
  import QrDialog from "../lib/components/QrDialog.svelte";
  import { baht, parseScaled, qty } from "../lib/format";
  import { onScan } from "../lib/scanner";
  import { shop, till } from "../lib/store.svelte";

  const SHOWN = 60;
  /** ราคาของไม่มีบาร์โค้ดที่ขายบ่อย เช่น น้ำแข็ง (บาท) */
  const OPEN_PRICES = [5, 10, 15, 20, 25];
  /** ปุ่มบนกล่องยอดเงินสีดำ */
  const ON_BLACK = "border-white/35 bg-white/10 px-2.5 font-semibold hover:bg-white/25 text-white max-[1100px]:px-1.5";
  /** สีประจำแบงก์ ช่วยให้กดถูกโดยไม่ต้องอ่าน */
  const NOTES = [
    { baht: 20, color: "#2f7d3b" },
    { baht: 50, color: "#1f63b0" },
    { baht: 100, color: "#b3282d" },
    { baht: 500, color: "#6b3f9c" },
    { baht: 1000, color: "#7a5230" },
  ];

  interface Editing {
    title: string;
    unit: string;
    fractional: boolean;
    current: number | null;
    apply: (qty: number) => void;
  }

  let entry = $state("");
  let picked = $state(0);
  /** เปิดรายการสินค้าให้เลือกโดยยังไม่ต้องพิมพ์ */
  let browsing = $state(false);
  let suggesting = $state(false);
  let problem = $state.raw<{ text: string; barcode: string | null } | null>(null);
  let payProblem = $state("");
  let saving = $state(false);
  let adding = $state<string | null>(null);
  let editing = $state.raw<Editing | null>(null);
  let pricing = $state(false);
  let choosing = $state(false);
  let discounting = $state.raw<{ key: string; of: number; current: number } | null>(null);
  let qr = $state.raw<{ total: number; print: boolean } | null>(null);
  let entryBox = $state<HTMLInputElement>(null!);
  let money: HTMLElement;

  // พิมพ์ "3*" แล้วยิง = เข้าบิล 3 ชิ้นในครั้งเดียว
  const parts = $derived(/^\s*([\d.๐-๙]+)\s*[*x×]\s*(.*)$/i.exec(entry));
  const times = $derived(parts ? parseScaled(parts[1]!, 3) : null);
  const text = $derived((parts ? parts[2]! : entry).trim().toLowerCase());
  const listed = $derived(browsing || suggesting);
  const matches = $derived(
    (text === ""
      ? [...shop.active]
      : shop.active
          .filter(
            (p) =>
              p.name.toLowerCase().includes(text) || p.barcode?.startsWith(text) || p.pack?.barcode?.startsWith(text),
          )
          // ชื่อที่ขึ้นต้นตรงกันมาก่อน
          .sort((a, b) => +b.name.toLowerCase().startsWith(text) - +a.name.toLowerCase().startsWith(text))
    )
      .slice(0, SHOWN)
      .flatMap((product) => (product.pack?.price ? [false, true] : [false]).map((pack) => ({ product, pack }))),
  );
  const products = $derived(new Map(shop.products.map((p) => [p.id, p])));

  const done = $derived(till.finished);
  const subtotal = $derived(done?.subtotal ?? till.quote?.subtotal ?? 0);
  const total = $derived(done?.total ?? till.quote?.total ?? 0);
  const vat = $derived(done ?? till.quote);
  const change = $derived.by(() => {
    if (done) return done.change;
    return till.method === "cash" && till.received !== null && till.quote ? till.received - total : 0;
  });
  const method = $derived(done?.pay_method ?? till.method);
  const customer = $derived(shop.customers.find((c) => c.id === (done?.customer_id ?? till.customerId)));
  /** ยอดค้างของคนนี้เมื่อรวมบิลบนจอ บิลที่บันทึกแล้วอยู่ในยอดค้างอยู่แล้ว */
  const owed = $derived((customer?.balance ?? 0) + (done ? 0 : total));
  const canQr = $derived(!!shop.settings?.promptpay_id);

  function put(product: Product, pack = false) {
    problem = null;
    payProblem = "";
    if (times || pack) till.add(product, times ?? 1000, pack);
    else if (product.fractional) {
      const { name: title, unit, fractional } = product;
      editing = { title, unit, fractional, current: null, apply: (value) => till.add(product, value) };
    }
    else till.add(product);
    beepOk();
    entry = "";
    browsing = false;
  }

  function putOpen(price: number, name = "") {
    problem = null;
    payProblem = "";
    till.addOpen(price, name, times ?? 1000);
    beepOk();
    entry = "";
    entryBox.focus();
  }

  function scan(code: string) {
    const found = shop.byBarcode(code);
    const product = found?.product;
    if (product?.active) return put(product, found?.pack);
    beepBad();
    entry = "";
    problem = product
      ? { text: `"${product.name}" เลิกขายแล้ว จึงไม่เข้าบิล`, barcode: null }
      : { text: `ไม่รู้จักบาร์โค้ด ${code} จึงไม่เข้าบิล`, barcode: code };
  }

  $effect(() => onScan(scan));
  // กลับมาพร้อมยิงหรือพิมพ์ทุกครั้งที่ปิดหน้าต่างย่อย
  $effect(() => {
    if (!qr && adding === null && !editing && !discounting && !pricing && !choosing) void tick().then(() => entryBox?.focus());
  });
  $effect(() => {
    picked = 0;
    suggesting = false;
    if (text === "") return;
    // รอสักครู่ก่อนเปิดรายการ ไม่งั้นจะกะพริบทุกครั้งที่ยิง
    const timer = setTimeout(() => (suggesting = true), 120);
    return () => clearTimeout(timer);
  });

  function browse() {
    browsing = true;
    entryBox.focus();
    entryBox.select();
  }

  function focusReceived() {
    if (till.method === "credit") {
      if (till.customerId === null) choosing = true;
      return;
    }
    money.querySelector<HTMLInputElement>("#received")?.focus();
  }

  function entryKey(event: KeyboardEvent) {
    if (event.key === "Escape") {
      entry = "";
      browsing = false;
    } else if (listed && (event.key === "ArrowDown" || event.key === "ArrowUp")) {
      event.preventDefault();
      picked = Math.max(0, Math.min(matches.length - 1, picked + (event.key === "ArrowDown" ? 1 : -1)));
    } else if (event.key === "Enter") {
      event.preventDefault();
      if (text === "" && !browsing) {
        if (till.lines.length && entry.trim() === "") focusReceived();
        return;
      }
      const found = shop.byBarcode(text) ?? matches[picked];
      if (found?.product.active) put(found.product, found.pack);
      else if (/^\d{4,}$/.test(text)) scan(text);
      else beepBad();
    }
  }

  function removeSelected() {
    if (till.selected !== null) till.remove(till.selected);
    entryBox.focus();
  }

  function hotkey(event: KeyboardEvent) {
    if (document.querySelector('[role="dialog"]') || event.ctrlKey || event.altKey || event.metaKey) return;
    const focused = document.activeElement;
    const typing = focused instanceof HTMLInputElement && (focused !== entryBox || entry !== "");
    if (event.key === "F2") {
      event.preventDefault();
      browse();
    } else if (event.key === "F5") {
      shop.screen = "bills";
    } else if (event.key === "F4" || event.key === "F1") {
      event.preventDefault();
      if (!event.repeat) void save(event.key === "F1");
    } else if (event.key === "Delete" && !typing) {
      event.preventDefault();
      removeSelected();
    } else if ((event.key === "ArrowDown" || event.key === "ArrowUp") && !typing && !event.defaultPrevented) {
      event.preventDefault();
      till.move(event.key === "ArrowDown" ? 1 : -1);
    } else if (event.key.length === 1 && focused === document.body) {
      entryBox.focus();
    }
  }

  function refuse(message: string) {
    payProblem = message;
    beepBad();
    focusReceived();
  }

  async function save(print: boolean) {
    if (saving || till.lines.length === 0) return;
    saving = true;
    payProblem = "";
    try {
      await till.settle();
      if (till.error || !till.quote) return beepBad();
      const wrong = money.querySelector<HTMLInputElement>('[aria-invalid="true"]');
      if (wrong) {
        beepBad();
        return wrong.focus();
      }
      const due = till.quote.total;
      if (till.method === "promptpay") qr = { total: due, print };
      else if (till.method === "credit") {
        if (till.customerId === null) {
          choosing = true;
          beepBad();
        } else await commit(due, 0, print);
      } else if (till.received === null && due > 0) refuse("ใส่เงินที่รับมาก่อน");
      else if ((till.received ?? 0) < due) refuse(`เงินไม่พอ ขาดอีก ${baht(due - (till.received ?? 0))} บาท`);
      else await commit(due, till.received ?? 0, print);
    } catch (error) {
      payProblem = String(error);
      beepBad();
      // ราคาอาจเพิ่งเปลี่ยน โหลดใหม่ให้ยอดบนจอตรงก่อนกดอีกครั้ง
      await shop.reload();
      till.refresh();
    } finally {
      saving = false;
    }
  }

  async function commit(due: number, received: number, print: boolean) {
    const payment = till.method === "credit" ? { credit: till.customerId! } : till.method;
    const sale = await api.createSale(till.cart, payment, received, due);
    till.finish(sale);
    beepOk();
    entryBox.focus();
    if (print) shop.printing = sale;
    // บิลบันทึกแล้ว ถ้าโหลดสต็อกใหม่ไม่ได้ต้องไม่ทำให้ดูเหมือนบันทึกไม่สำเร็จ
    shop.reload().catch((error) => shop.toast(String(error), true));
  }

  function addNote(amount: number) {
    payProblem = "";
    till.received = (till.received ?? 0) + amount * 100;
    focusReceived();
  }

  function setUnit(unit: "baht" | "percent") {
    till.discountUnit = unit;
    till.refresh();
    money.querySelector<HTMLInputElement>("#discount")?.focus();
  }

  /** เลื่อนให้เห็นแถวที่เลือกเสมอ แม้รายการจะยาว */
  const follow = (active: boolean, count: number) => (row: HTMLElement) => {
    if (active && count) row.scrollIntoView({ block: "nearest" });
  };
</script>

<svelte:window onkeydown={hotkey} />

{#snippet choice(label: string, on: boolean, pick: () => void, disabled = false, title = "")}
  <Toggle size="sm" class="font-semibold" bind:pressed={() => on, pick} {disabled} {title}>{label}</Toggle>
{/snippet}

<div class="flex h-full flex-col gap-2.5 p-2.5">
  <div class="flex gap-2" role="toolbar" aria-label="คำสั่งขาย">
    <Button variant="outline" class="tool" disabled={!till.lines.length || saving} onclick={() => save(false)}>
      <span class="text-primary"><Icon name="save" /></span>บันทึกการขาย <Kbd>F4</Kbd>
    </Button>
    <Button variant="outline" class="tool" disabled={!till.lines.length || saving} onclick={() => save(true)}>
      <span class="text-primary"><Icon name="print" /></span>บันทึกและพิมพ์ <Kbd>F1</Kbd>
    </Button>
    <Button variant="outline" class="tool" disabled={till.selected === null} onclick={removeSelected}>
      <span class="text-destructive"><Icon name="trash" /></span>ลบสินค้า <Kbd>Del</Kbd>
    </Button>
    <Button variant="outline" class="tool" onclick={() => (shop.screen = "bills")}>
      <span class="text-destructive"><Icon name="back" /></span>คืนสินค้า <Kbd>F5</Kbd>
    </Button>
    <p
      class="ml-auto flex min-w-0 flex-1 items-center justify-center rounded-md bg-bar px-3 text-lg font-semibold whitespace-nowrap text-white max-[1100px]:text-base"
    >
      ทั้งหมด ({till.lines.length}) รายการ
    </p>
  </div>

  <div class="relative flex items-center gap-3 rounded-xl border bg-card p-2 pl-4 shadow-xs">
    <label for="entry" class="flex items-center gap-2.5 text-xl font-bold whitespace-nowrap max-[1100px]:text-lg">
      <span class="text-primary"><Icon name="barcode" size={28} /></span>รหัสสินค้า (บาร์โค้ด)
    </label>
    <Input
      id="entry"
      bind:ref={entryBox}
      bind:value={entry}
      onkeydown={entryKey}
      onblur={() => (browsing = false)}
      class="h-12 min-w-0 flex-1 bg-muted text-xl font-semibold"
      placeholder="ยิงบาร์โค้ด หรือพิมพ์ชื่อ"
      autocomplete="off"
    />
    <Button variant="outline" class="h-12" onpointerdown={(e) => e.preventDefault()} onclick={browse}>
      <Icon name="search" />ค้นหาสินค้า <Kbd>F2</Kbd>
    </Button>
    {#if listed}
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <ul
        class="absolute inset-x-0 top-full z-20 mt-1 max-h-[55vh] overflow-y-auto rounded-md border bg-popover p-1 shadow-md"
        onpointerdown={(e) => e.preventDefault()}
      >
        {#each matches as { product, pack }, index (`${product.id}${pack}`)}
          <li {@attach follow(index === picked, 1)}>
            <button
              tabindex="-1"
              class={[
                "flex min-h-11 w-full items-center gap-4 rounded-sm px-4 text-left text-lg",
                index === picked ? "bg-primary text-primary-foreground" : "hover:bg-accent",
              ]}
              onclick={() => put(product, pack)}
            >
              <span class="min-w-0 flex-1 truncate">
                {product.name}
                {#if pack}<b>ยก{product.pack!.unit}</b> ({product.pack!.size} {product.unit}){/if}
              </span>
              <span class="text-base opacity-80">เหลือ {qty(product.stock)} {product.unit}</span>
              <span class="w-24 text-right font-semibold">{baht(pack ? product.pack!.price! : product.price)}</span>
            </button>
          </li>
        {:else}
          <li class="px-5 py-3 text-muted-foreground">
            {text === "" ? "ยังไม่มีสินค้า เพิ่มได้ที่เมนูสินค้า" : `ไม่พบสินค้าที่ตรงกับ "${text}"`}
          </li>
        {/each}
      </ul>
    {/if}
  </div>

  {#if problem}
    <div class="flex items-center gap-3 rounded-xl bg-destructive/10 py-1.5 pr-2 pl-5 text-lg text-destructive" role="alert">
      <Icon name="warning" />
      <span class="mr-auto font-medium">{problem.text}</span>
      {#if problem.barcode}
        <Button variant="outline" onclick={() => (adding = problem?.barcode ?? null)}><Icon name="plus" />เพิ่มสินค้านี้</Button>
      {/if}
      <Button variant="ghost" size="icon" onclick={() => (problem = null)} aria-label="ปิดข้อความ"><Icon name="close" /></Button>
    </div>
  {/if}

  <section bind:this={money} class="grid grid-cols-[1.15fr_1fr] gap-2.5" aria-label="ยอดเงิน">
    <div class="flex flex-col overflow-hidden rounded-xl border bg-card shadow-xs">
      <div class="flex items-center justify-between bg-due px-4 py-1.5 text-white">
        <span class="font-semibold">รวมเป็นเงิน (บาท)</span>
        <output class="text-3xl font-bold" aria-label="รวมเป็นเงิน">{baht(subtotal)}</output>
      </div>
      <div class="flex min-h-[58px] items-center gap-2 px-4 py-1.5">
        <label for="discount" class="mr-auto font-semibold">ส่วนลดพิเศษ</label>
        {#if done}
          <span class="text-xl font-semibold">{baht(done.discount)}</span>
        {:else}
          <div class="w-32">
            {#key till.round}
              <NumberField
                id="discount"
                quiet
                bind:value={till.discountInput}
                onvalue={() => till.refresh()}
                onkeydown={(e) => e.key === "Enter" && focusReceived()}
                placeholder="0"
                class="min-h-10 text-xl font-semibold"
              />
            {/key}
          </div>
          <div class="flex gap-1 rounded-lg bg-muted p-1" role="group" aria-label="หน่วยส่วนลด">
            {@render choice("บาท", till.discountUnit === "baht", () => setUnit("baht"))}
            {@render choice("%", till.discountUnit === "percent", () => setUnit("percent"))}
          </div>
        {/if}
      </div>
      <div class="flex flex-1 flex-col justify-between gap-2 bg-total px-4 pt-2 pb-2.5 text-white">
        <div class="flex items-center justify-between gap-3">
        <div>
          <div class="text-lg font-semibold">สรุปยอดเงิน (บาท)</div>
          {#if vat && vat.vat_mode !== "none"}
            <div class="text-sm text-white/75">
              VAT 7% {vat.vat_mode === "included" ? "รวมแล้ว" : "บวกเพิ่ม"}
              {baht(vat.vat)}
            </div>
          {/if}
        </div>
        <output class="text-6xl leading-none font-bold tracking-tight max-[1100px]:text-5xl" aria-label="สรุปยอดเงิน"
          >{baht(total)}</output
        >
        </div>
        <div class="flex items-center gap-1.5" role="group" aria-label="ของไม่มีบาร์โค้ด">
          <span class="mr-auto text-sm leading-tight font-semibold whitespace-nowrap text-white/85">ของไม่มี<br />บาร์โค้ด</span>
          {#each OPEN_PRICES as price (price)}
            <Button size="sm" class={ON_BLACK} aria-label="เพิ่มของราคา {price} บาท" onclick={() => putOpen(price * 100)}
              >{price} บาท</Button
            >
          {/each}
          <Button size="sm" class={ON_BLACK} onclick={() => (pricing = true)}>ราคาอื่น</Button>
        </div>
      </div>
    </div>

    <div class="flex flex-col overflow-hidden rounded-xl border bg-card shadow-xs">
      <div class="flex items-center gap-2 px-3 pt-2">
        <label for="received" class={["mr-auto font-semibold whitespace-nowrap", method === "credit" && "text-destructive"]}>
          {method === "credit" ? "ยังไม่จ่าย" : "รับเงินมา (บาท)"}
        </label>
        <div class="flex gap-1 rounded-lg bg-muted p-1" role="group" aria-label="วิธีจ่าย">
          {@render choice("เงินสด", method === "cash", () => {
            till.method = "cash";
            void tick().then(focusReceived);
          }, !!done)}
          {@render choice(
            "พร้อมเพย์",
            method === "promptpay",
            () => {
              till.method = "promptpay";
              payProblem = "";
              entryBox.focus();
            },
            !!done || !canQr,
            canQr ? "" : "ใส่เบอร์พร้อมเพย์ในหน้าตั้งค่าก่อน",
          )}
          {@render choice("เซ็นไว้", method === "credit", () => {
            till.method = "credit";
            payProblem = "";
            choosing = true;
          }, !!done)}
        </div>
      </div>
      <div class="flex flex-col gap-2 px-3 py-2">
        {#if method === "credit"}
          <button
            class="flex min-h-[54px] w-full items-center gap-3 rounded-md border bg-card px-3 text-left shadow-xs not-disabled:hover:bg-accent"
            disabled={!!done}
            onclick={() => (choosing = true)}
          >
            <span class="text-primary"><Icon name="debts" /></span>
            {#if customer}
              <span class="min-w-0 flex-1 truncate text-2xl font-bold">{customer.name}</span>
              {#if !done}<span class="text-sm whitespace-nowrap text-primary">เปลี่ยนคน</span>{/if}
            {:else}
              <span class="text-lg font-semibold text-primary">เลือกว่าใครเซ็น</span>
            {/if}
          </button>
        {:else if done}
          <p class="flex min-h-[54px] items-center justify-end px-3 text-3xl font-bold">{baht(done.received)}</p>
        {:else if till.method === "promptpay"}
          <p class="flex min-h-[54px] items-center justify-center text-muted-foreground">กดบันทึกการขายเพื่อแสดง QR</p>
        {:else}
          {#key till.round}
            <NumberField
              id="received"
              quiet
              bind:value={till.received}
              onvalue={() => (payProblem = "")}
              onkeydown={(e) => {
                if (e.key === "Enter") void save(false);
                else if (e.key === "Escape") entryBox.focus();
              }}
              placeholder="0.00"
              class="min-h-12 text-3xl font-bold"
            />
          {/key}
        {/if}
        <div class="grid grid-cols-6 gap-1.5">
          <Button variant="outline"
            class="h-10 px-1"
            disabled={!till.quote || till.method !== "cash"}
            onclick={() => {
              till.received = total;
              payProblem = "";
              focusReceived();
            }}>พอดี</Button
          >
          {#each NOTES as note (note.baht)}
            <Button variant="outline"
              class="h-10 border-transparent px-1 font-bold text-white hover:border-transparent hover:text-white hover:brightness-110"
              style="background: {note.color}"
              disabled={!till.lines.length || till.method !== "cash"}
              aria-label="รับแบงก์ {note.baht}"
              onclick={() => addNote(note.baht)}>{note.baht}</Button
            >
          {/each}
        </div>
      </div>
      <div class="mt-auto flex min-h-16 items-center justify-between bg-total px-4 py-2 text-white">
        {#if method === "credit"}
          <span class="text-lg font-semibold">{customer ? "ค้างรวม (บาท)" : "ยอดที่จะเซ็น (บาท)"}</span>
          <output class="text-5xl leading-none font-bold tracking-tight text-[#ffd27a] max-[1100px]:text-4xl" aria-label="ค้างรวม"
            >{baht(owed)}</output
          >
        {:else}
          <span class="text-lg font-semibold">{change < 0 ? "ขาดอีก (บาท)" : "เงินทอน (บาท)"}</span>
          <output
            class={[
              "text-5xl leading-none font-bold tracking-tight max-[1100px]:text-4xl",
              change < 0 ? "text-[#ffb4a8]" : change > 0 && "text-[#8ff0b5]",
            ]}
            aria-label="เงินทอน">{baht(Math.abs(change))}</output
          >
        {/if}
      </div>
    </div>
  </section>

  {#if till.error || payProblem}
    <p class="rounded-lg bg-destructive/10 px-4 py-2 text-lg font-medium text-destructive" role="alert">
      {till.error || payProblem}
    </p>
  {/if}

  <Card.Root class="gap-0 p-0 min-h-0 flex-1 overflow-y-auto">
    <Table.Root class="bill">
      <Table.Header>
        <Table.Row>
          <Table.Head class="min-w-38">รหัสสินค้า</Table.Head><Table.Head class="w-full">ชื่อสินค้า</Table.Head><Table.Head class="text-right whitespace-nowrap">ส่วนลด</Table.Head>
          <Table.Head class="min-w-34 text-center!">จำนวน</Table.Head><Table.Head>หน่วย</Table.Head><Table.Head class="text-right whitespace-nowrap">ราคาขาย</Table.Head><Table.Head class="text-right whitespace-nowrap">รวมเป็นเงิน</Table.Head>
        </Table.Row>
      </Table.Header>
      <Table.Body>
        {#each till.lines as line (line.key)}
          {const product = $derived(line.product_id === null ? undefined : products.get(line.product_id))}
          {const quoted = $derived(till.priced.get(line.key))}
          {const name = $derived(product?.name ?? (line.name || "สินค้าทั่วไป"))}
          {const pack = $derived(line.pack ? product?.pack : null)}
          {const unit = $derived(pack?.unit ?? product?.unit ?? "ชิ้น")}
          {const fractional = $derived(!line.pack && (product?.fractional ?? false))}
          {const active = $derived(line.key === till.selected)}
          {const tint = (color: string) => (active ? "" : color)}
            <!-- เลือกแถวด้วยคีย์บอร์ดได้จากปุ่มลูกศร -->
            <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
            <Table.Row
              class={["scroll-mt-12", active && "bg-primary text-primary-foreground hover:bg-primary"]}
              aria-current={active ? "true" : undefined}
              onclick={() => {
                till.selected = line.key;
                entryBox.focus();
              }}
              {@attach follow(active, line.qty)}
            >
              <Table.Cell class={["whitespace-nowrap", tint("bg-col-code")]}>{(line.pack ? pack?.barcode : product?.barcode) ?? "-"}</Table.Cell>
              <Table.Cell>
                <span class="text-lg font-semibold">{name}</span>
                {#if pack && product}
                  <span class="ml-1 opacity-80">({qty(line.qty * pack.size)} {product.unit})</span>
                {/if}
                {#if quoted?.short && product}
                  <span class={["ml-2 inline-flex items-center gap-1 text-sm", tint("text-warning")]}>
                    <Icon name="warning" size={16} />ในระบบเหลือ {qty(product.stock)} {product.unit}
                  </span>
                {/if}
              </Table.Cell>
              <Table.Cell class="text-right whitespace-nowrap">
                <button
                  class="min-h-9 rounded-md px-2 underline decoration-dotted underline-offset-4"
                  title="ใส่ส่วนลดรายการนี้"
                  aria-label="ส่วนลด {name}"
                  onclick={() =>
                    (discounting = {
                      key: line.key,
                      of: (quoted?.total ?? 0) + (quoted?.discount ?? 0),
                      current: line.discount,
                    })}>{line.discount ? baht(line.discount) : "-"}</button
                >
              </Table.Cell>
              <Table.Cell class={tint("bg-col-qty")}>
                <div class="flex items-center justify-center">
                  {#if !fractional}
                    <button
                      class="grid size-9 place-items-center rounded-md hover:bg-black/10"
                      aria-label="ลดจำนวน {name}"
                      onclick={() => till.setQty(line.key, line.qty - 1000)}><Icon name="minus" size={17} /></button
                    >
                  {/if}
                  <button
                    class="min-h-9 min-w-10 rounded-md px-1 text-xl font-bold underline decoration-dotted decoration-1 underline-offset-4"
                    title="แก้จำนวน"
                    aria-label="จำนวน {name} {qty(line.qty)}"
                    onclick={() => (editing = {
                        title: name,
                        unit,
                        fractional,
                        current: line.qty,
                        apply: (value) => till.setQty(line.key, value),
                      })}>{qty(line.qty)}</button
                  >
                  {#if !fractional}
                    <button
                      class="grid size-9 place-items-center rounded-md hover:bg-black/10"
                      aria-label="เพิ่มจำนวน {name}"
                      onclick={() => till.setQty(line.key, line.qty + 1000)}><Icon name="plus" size={17} /></button
                    >
                  {/if}
                </div>
              </Table.Cell>
              <Table.Cell class="whitespace-nowrap">
                {#if product?.pack?.price}
                  {const other = $derived(line.pack ? product.unit : product.pack.unit)}
                  <button
                    class="min-h-9 rounded-md px-1 underline decoration-dotted underline-offset-4"
                    title="เปลี่ยนเป็นขายเป็น{other}"
                    aria-label="หน่วย {name} {unit} เปลี่ยนเป็น{other}"
                    onclick={() => till.switchPack(line.key)}>{unit}</button
                  >
                {:else}{unit}{/if}
              </Table.Cell>
              <Table.Cell class={["text-right whitespace-nowrap", tint("bg-col-price")]}>{baht(pack?.price ?? product?.price ?? line.price)}</Table.Cell>
              <Table.Cell class={["text-right text-xl font-bold whitespace-nowrap", tint("bg-col-sum")]}>{quoted ? baht(quoted.total) : ""}</Table.Cell>
            </Table.Row>
        {/each}
      </Table.Body>
    </Table.Root>
    {#if till.lines.length === 0}
      <div class="flex flex-col items-center px-4 py-8 text-center">
        {#if done}
          <p class="text-2xl font-semibold">บันทึกบิล {done.receipt_no} แล้ว</p>
          <p class="mt-1 text-muted-foreground">
            {done.customer_name ? `เซ็นไว้ชื่อ ${done.customer_name} ดูได้ที่เมนูค้างจ่าย` : "ยิงของลูกค้าคนถัดไปได้เลย"}
          </p>
          <Button variant="outline"
            class="mt-3"
            onclick={() => {
              shop.printing = done;
              entryBox.focus();
            }}><Icon name="print" />พิมพ์ใบเสร็จ</Button
          >
        {:else}
          <p class="text-2xl font-semibold">พร้อมขาย ยิงสินค้าได้เลย</p>
          <p class="mt-1 text-muted-foreground">ของหลายชิ้นพิมพ์จำนวนก่อนยิง เช่น 3* ของไม่มีบาร์โค้ดให้พิมพ์ชื่อ</p>
        {/if}
      </div>
    {/if}
  </Card.Root>
</div>

{#if qr}
  {const { total: due, print } = $derived(qr)}
  <QrDialog total={due} onconfirm={() => commit(due, due, print)} onclose={() => (qr = null)} />
{/if}
{#if adding !== null}
  <ProductDialog barcode={adding} onsaved={put} onclose={() => (adding = null)} />
{/if}
{#if choosing}
  <CustomerPicker onpick={(c) => (till.customerId = c.id)} onclose={() => (choosing = false)} />
{/if}
{#if pricing}
  <OpenItemDialog onconfirm={putOpen} onclose={() => (pricing = false)} />
{/if}
{#if editing}
  {const { title, unit, fractional, current, apply } = $derived(editing)}
  <AmountDialog
    {title}
    label={fractional ? "ชั่งได้" : "จำนวน"}
    suffix={unit}
    digits={3}
    initial={current}
    onconfirm={apply}
    onclose={() => (editing = null)}
  />
{/if}
{#if discounting}
  {const { key, of, current } = $derived(discounting)}
  <AmountDialog
    title="ส่วนลดรายการนี้"
    label="ลดให้"
    suffix="บาท"
    digits={2}
    initial={current || null}
    percentOf={of}
    allowZero
    onconfirm={(value) => till.setLineDiscount(key, value)}
    onclose={() => (discounting = null)}
  />
{/if}

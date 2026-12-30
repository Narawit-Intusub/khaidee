<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Toggle } from "$lib/components/ui/toggle";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
  import { Textarea } from "$lib/components/ui/textarea";
  import * as Card from "$lib/components/ui/card";
  import { open, save } from "@tauri-apps/plugin-dialog";
  import { api, type DataInfo, type Settings } from "../lib/api";
  import Modal from "../lib/components/Modal.svelte";
  import { date, isoDay } from "../lib/format";
  import { shop, till } from "../lib/store.svelte";
  import { idNumber, only, phone } from "../lib/typing";

  let form = $state<Settings>({ ...shop.settings! });
  let error = $state("");
  let info = $state.raw<DataInfo | null>(null);
  let restoring = $state<string | null>(null);
  let restoreError = $state("");
  let testQr = $state("");

  const dirty = $derived(JSON.stringify(form) !== JSON.stringify(shop.settings));
  const filters = [{ name: "ไฟล์สำรองขายดี", extensions: ["db"] }];

  const loadInfo = async () => (info = await api.dataInfo());
  void loadInfo();

  async function saveForm(event: SubmitEvent) {
    event.preventDefault();
    try {
      shop.settings = await api.saveSettings($state.snapshot(form));
      form = { ...shop.settings };
      error = "";
      shop.toast("บันทึกการตั้งค่าแล้ว");
      // VAT อาจเปลี่ยน ยอดของบิลที่ค้างอยู่จึงต้องคิดใหม่
      till.refresh();
    } catch (e) {
      error = String(e);
    }
  }

  async function preview() {
    try {
      testQr = await api.promptpayQr(form.promptpay_id, 100);
      error = "";
    } catch (e) {
      testQr = "";
      error = String(e);
    }
  }

  async function backup() {
    const path = await save({ defaultPath: `ขายดี-สำรอง-${isoDay()}.db`, filters });
    if (!path) return;
    try {
      await api.backupTo(path);
      shop.toast("สำรองข้อมูลแล้ว");
    } catch (e) {
      shop.toast(String(e), true);
    }
  }

  async function chooseRestore() {
    restoreError = "";
    restoring = await open({ filters, defaultPath: info?.backup_dir });
  }

  async function restore() {
    if (!restoring) return;
    try {
      await api.restoreFrom(restoring);
      till.clear();
      await shop.load();
      form = { ...shop.settings! };
      restoring = null;
      shop.toast("กู้คืนข้อมูลแล้ว");
      void loadInfo();
    } catch (e) {
      restoreError = String(e);
    }
  }
</script>

<div class="h-full overflow-y-auto">
  <form class="mx-auto max-w-3xl p-5" onsubmit={saveForm}>
    <header class="sticky top-0 z-10 -mx-2 flex items-center justify-between bg-background px-2 py-3">
      <h1 class="text-2xl font-semibold">ตั้งค่า</h1>
      <Button type="submit" class="min-w-32" disabled={!dirty}>บันทึก</Button>
    </header>
    {#if error}<p class="mb-4 rounded-lg bg-destructive/10 px-4 py-3 text-destructive" role="alert">{error}</p>{/if}

    <Card.Root class="gap-0 p-6">
      <h2 class="mb-4 text-lg font-semibold">ข้อมูลร้านบนใบเสร็จ</h2>
      <div class="grid grid-cols-2 gap-4">
        <div>
          <Label class="mb-2" for="shop">ชื่อร้าน</Label>
          <Input id="shop" bind:value={form.shop_name} />
        </div>
        <div>
          <Label class="mb-2" for="phone">เบอร์โทร</Label>
          <Input id="phone" inputmode="tel" bind:value={form.phone} {@attach only(phone)} />
        </div>
        <div class="col-span-2">
          <Label class="mb-2" for="address">ที่อยู่</Label>
          <Textarea id="address" rows={2} bind:value={form.address}></Textarea>
        </div>
        <div>
          <Label class="mb-2" for="footer">ข้อความท้ายใบเสร็จ</Label>
          <Input id="footer" bind:value={form.receipt_footer} />
        </div>
        <div>
          <span class="mb-2 block text-sm leading-none font-medium">ขนาดกระดาษ</span>
          <div class="flex gap-2">
            {#each [58, 80] as mm (mm)}
              <Toggle variant="outline" bind:pressed={() => form.paper_mm === mm, () => (form.paper_mm = mm)}
                >{mm} มม.</Toggle
              >
            {/each}
          </div>
        </div>
      </div>
    </Card.Root>

    <Card.Root class="gap-0 mt-4 p-6">
      <h2 class="mb-4 text-lg font-semibold">พร้อมเพย์</h2>
      <div class="flex items-end gap-3">
        <div class="flex-1">
          <Label class="mb-2" for="promptpay">เบอร์มือถือ หรือเลข 13 หลักที่ผูกพร้อมเพย์</Label>
          <Input
            id="promptpay"
            inputmode="numeric"
            {@attach only(idNumber)}
            bind:value={form.promptpay_id}
            oninput={() => (testQr = "")}
            autocomplete="off"
          />
        </div>
        <Button variant="outline" disabled={!form.promptpay_id} onclick={preview}>ทดสอบ QR</Button>
      </div>
      {#if testQr}
        <div class="mt-4 flex items-center gap-5">
          <div class="overflow-hidden rounded-xl border border-border bg-white [&>svg]:size-44">{@html testQr}</div>
          <p>
            สแกนด้วยแอปธนาคาร แล้วดูว่าชื่อผู้รับเป็นของร้านและยอดเป็น 1.00 บาท<br />
            <span class="text-muted-foreground">ดูอย่างเดียวพอ ไม่ต้องกดโอน</span>
          </p>
        </div>
      {/if}
    </Card.Root>

    <Card.Root class="gap-0 mt-4 p-6">
      <h2 class="mb-4 text-lg font-semibold">ภาษีมูลค่าเพิ่ม (VAT 7%)</h2>
      <div class="flex flex-wrap gap-2" role="group" aria-label="แบบ VAT">
        {#each [["none", "ไม่ได้จด VAT"], ["included", "รวมในราคาขายแล้ว"], ["excluded", "บวกเพิ่มจากราคาขาย"]] as const as [mode, label] (mode)}
          <Toggle variant="outline" bind:pressed={() => form.vat_mode === mode, () => (form.vat_mode = mode)}
            >{label}</Toggle
          >
        {/each}
      </div>
      {#if form.vat_mode !== "none"}
        <div class="mt-4 max-w-sm">
          <Label class="mb-2" for="tax">เลขประจำตัวผู้เสียภาษี 13 หลัก</Label>
          <Input id="tax" inputmode="numeric" bind:value={form.tax_id} {@attach only(idNumber)} autocomplete="off" />
        </div>
        <p class="mt-1 text-sm text-muted-foreground">คิด VAT ทั้งบิลเท่ากันทุกสินค้า ยังไม่รองรับสินค้าที่ได้รับยกเว้น VAT</p>
      {/if}
    </Card.Root>

    <Card.Root class="gap-0 mt-4 p-6">
      <h2 class="mb-4 text-lg font-semibold">สีหน้าจอ</h2>
      <div class="flex gap-2">
        {#each [["system", "ตามเครื่อง"], ["light", "สว่าง"], ["dark", "มืด"]] as const as [theme, label] (theme)}
          <Toggle variant="outline" bind:pressed={() => form.theme === theme, () => (form.theme = theme)}
            >{label}</Toggle
          >
        {/each}
      </div>
    </Card.Root>

    {#if !shop.demo}
      <Card.Root class="gap-0 mt-4 p-6">
        <h2 class="text-lg font-semibold">สำรองข้อมูล</h2>
        <p class="mt-1 text-muted-foreground">
          สำรองในเครื่องให้อัตโนมัติวันละครั้ง เก็บ 14 วันล่าสุด{info?.last_backup
            ? ` ครั้งล่าสุด ${date(info.last_backup)}`
            : ""}
        </p>
        <p class="mt-1 text-muted-foreground">ควรสำรองลงแฟลชไดรฟ์ด้วยเป็นประจำ เผื่อเครื่องเสียหรือหาย</p>
        <div class="mt-4 flex gap-3">
          <Button variant="outline" onclick={backup}>สำรองไปที่อื่น</Button>
          <Button variant="outline" onclick={chooseRestore}>กู้คืนจากไฟล์</Button>
        </div>
        {#if info}<p class="mt-4 text-sm break-all text-muted-foreground select-text">ข้อมูลอยู่ที่ {info.data_dir}</p>{/if}
      </Card.Root>
    {/if}

    <Card.Root class="gap-0 mt-4 p-6">
      <h2 class="text-lg font-semibold">ลองกับข้อมูลตัวอย่าง</h2>
      {#if shop.demo}
        <p class="mt-1 text-muted-foreground">
          ตอนนี้อยู่ในร้านตัวอย่าง เมื่อออกแล้วข้อมูลที่ลองไว้จะถูกลบ ส่วนข้อมูลร้านจริงยังอยู่ครบ
        </p>
      {:else}
        <p class="mt-1 text-muted-foreground">
          เปิดร้านตัวอย่างที่มีสินค้า บิลย้อนหลัง และคนที่เซ็นไว้ให้พร้อม ลองขาย แก้ หรือลบได้เต็มที่
          ข้อมูลร้านจริงแยกเก็บไว้ ไม่ปนกัน
        </p>
      {/if}
      <div class="mt-4">
        <Button variant="outline" disabled={shop.switching} onclick={() => shop.switchShop(!shop.demo)}>
          {shop.switching ? "กำลังเตรียมข้อมูล…" : shop.demo ? "ออกจากร้านตัวอย่าง" : "เปิดร้านตัวอย่าง"}
        </Button>
      </div>
    </Card.Root>
  </form>
</div>

{#if restoring}
  <Modal title="กู้คืนข้อมูล" width="30rem" onclose={() => (restoring = null)}>
    <p>ข้อมูลตอนนี้ทั้งหมดจะถูกแทนที่ด้วยข้อมูลในไฟล์</p>
    <p class="mt-2 rounded-lg bg-muted px-3 py-2 text-sm break-all">{restoring}</p>
    <p class="mt-2 text-muted-foreground">โปรแกรมจะเก็บข้อมูลปัจจุบันไว้ในโฟลเดอร์สำรองก่อน ถ้าเลือกผิดไฟล์ยังย้อนกลับได้</p>
    {#if restoreError}
      <p class="mt-4 rounded-lg bg-destructive/10 px-4 py-3 text-destructive" role="alert">{restoreError}</p>
    {/if}
    <div class="mt-6 grid grid-cols-2 gap-3">
      <Button variant="outline" onclick={() => (restoring = null)}>ไม่กู้คืน</Button>
      <Button variant="destructive" onclick={restore}>แทนที่ข้อมูล</Button>
    </div>
  </Modal>
{/if}

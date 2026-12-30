<script lang="ts">
  import { open, save } from "@tauri-apps/plugin-dialog";
  import { api, type DataInfo, type Settings } from "../lib/api";
  import Modal from "../lib/components/Modal.svelte";
  import { date, isoDay } from "../lib/format";
  import { shop, till } from "../lib/store.svelte";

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
    <header class="sticky top-0 z-10 -mx-2 flex items-center justify-between bg-bg px-2 py-3">
      <h1 class="text-2xl font-semibold">ตั้งค่า</h1>
      <button class="btn btn-primary min-w-32" disabled={!dirty}>บันทึก</button>
    </header>
    {#if error}<p class="mb-4 rounded-lg bg-danger-soft px-4 py-3 text-danger" role="alert">{error}</p>{/if}

    <section class="panel p-6">
      <h2 class="mb-4 text-lg font-semibold">ข้อมูลร้านบนใบเสร็จ</h2>
      <div class="grid grid-cols-2 gap-4">
        <div>
          <label class="label" for="shop">ชื่อร้าน</label>
          <input id="shop" class="field" bind:value={form.shop_name} />
        </div>
        <div>
          <label class="label" for="phone">เบอร์โทร</label>
          <input id="phone" class="field" bind:value={form.phone} />
        </div>
        <div class="col-span-2">
          <label class="label" for="address">ที่อยู่</label>
          <textarea id="address" class="field" rows="2" bind:value={form.address}></textarea>
        </div>
        <div>
          <label class="label" for="footer">ข้อความท้ายใบเสร็จ</label>
          <input id="footer" class="field" bind:value={form.receipt_footer} />
        </div>
        <div>
          <span class="label">ขนาดกระดาษ</span>
          <div class="flex gap-2">
            {#each [58, 80] as mm (mm)}
              <button type="button" class="chip" aria-pressed={form.paper_mm === mm} onclick={() => (form.paper_mm = mm)}
                >{mm} มม.</button
              >
            {/each}
          </div>
        </div>
      </div>
    </section>

    <section class="panel mt-4 p-6">
      <h2 class="mb-4 text-lg font-semibold">พร้อมเพย์</h2>
      <div class="flex items-end gap-3">
        <div class="flex-1">
          <label class="label" for="promptpay">เบอร์มือถือ หรือเลข 13 หลักที่ผูกพร้อมเพย์</label>
          <input
            id="promptpay"
            class="field"
            bind:value={form.promptpay_id}
            oninput={() => (testQr = "")}
            autocomplete="off"
          />
        </div>
        <button type="button" class="btn" disabled={!form.promptpay_id} onclick={preview}>ทดสอบ QR</button>
      </div>
      {#if testQr}
        <div class="mt-4 flex items-center gap-5">
          <div class="overflow-hidden rounded-xl border border-line bg-white [&>svg]:size-44">{@html testQr}</div>
          <p>
            สแกนด้วยแอปธนาคาร แล้วดูว่าชื่อผู้รับเป็นของร้านและยอดเป็น 1.00 บาท<br />
            <span class="text-muted">ดูอย่างเดียวพอ ไม่ต้องกดโอน</span>
          </p>
        </div>
      {/if}
    </section>

    <section class="panel mt-4 p-6">
      <h2 class="mb-4 text-lg font-semibold">ภาษีมูลค่าเพิ่ม (VAT 7%)</h2>
      <div class="flex flex-wrap gap-2" role="group" aria-label="แบบ VAT">
        {#each [["none", "ไม่ได้จด VAT"], ["included", "รวมในราคาขายแล้ว"], ["excluded", "บวกเพิ่มจากราคาขาย"]] as const as [mode, label] (mode)}
          <button type="button" class="chip" aria-pressed={form.vat_mode === mode} onclick={() => (form.vat_mode = mode)}
            >{label}</button
          >
        {/each}
      </div>
      {#if form.vat_mode !== "none"}
        <div class="mt-4 max-w-sm">
          <label class="label" for="tax">เลขประจำตัวผู้เสียภาษี 13 หลัก</label>
          <input id="tax" class="field" bind:value={form.tax_id} autocomplete="off" />
        </div>
        <p class="hint">คิด VAT ทั้งบิลเท่ากันทุกสินค้า ยังไม่รองรับสินค้าที่ได้รับยกเว้น VAT</p>
      {/if}
    </section>

    <section class="panel mt-4 p-6">
      <h2 class="mb-4 text-lg font-semibold">สีหน้าจอ</h2>
      <div class="flex gap-2">
        {#each [["system", "ตามเครื่อง"], ["light", "สว่าง"], ["dark", "มืด"]] as const as [theme, label] (theme)}
          <button type="button" class="chip" aria-pressed={form.theme === theme} onclick={() => (form.theme = theme)}
            >{label}</button
          >
        {/each}
      </div>
    </section>

    <section class="panel mt-4 p-6">
      <h2 class="text-lg font-semibold">สำรองข้อมูล</h2>
      <p class="mt-1 text-muted">
        สำรองในเครื่องให้อัตโนมัติวันละครั้ง เก็บ 14 วันล่าสุด{info?.last_backup
          ? ` ครั้งล่าสุด ${date(info.last_backup)}`
          : ""}
      </p>
      <p class="mt-1 text-muted">ควรสำรองลงแฟลชไดรฟ์ด้วยเป็นประจำ เผื่อเครื่องเสียหรือหาย</p>
      <div class="mt-4 flex gap-3">
        <button type="button" class="btn" onclick={backup}>สำรองไปที่อื่น</button>
        <button type="button" class="btn" onclick={chooseRestore}>กู้คืนจากไฟล์</button>
      </div>
      {#if info}<p class="mt-4 text-sm break-all text-muted select-text">ข้อมูลอยู่ที่ {info.data_dir}</p>{/if}
    </section>
  </form>
</div>

{#if restoring}
  <Modal title="กู้คืนข้อมูล" width="30rem" onclose={() => (restoring = null)}>
    <p>ข้อมูลตอนนี้ทั้งหมดจะถูกแทนที่ด้วยข้อมูลในไฟล์</p>
    <p class="mt-2 rounded-lg bg-sunken px-3 py-2 text-sm break-all">{restoring}</p>
    <p class="mt-2 text-muted">โปรแกรมจะเก็บข้อมูลปัจจุบันไว้ในโฟลเดอร์สำรองก่อน ถ้าเลือกผิดไฟล์ยังย้อนกลับได้</p>
    {#if restoreError}
      <p class="mt-4 rounded-lg bg-danger-soft px-4 py-3 text-danger" role="alert">{restoreError}</p>
    {/if}
    <div class="mt-6 grid grid-cols-2 gap-3">
      <button class="btn" onclick={() => (restoring = null)}>ไม่กู้คืน</button>
      <button class="btn btn-danger" onclick={restore}>แทนที่ข้อมูล</button>
    </div>
  </Modal>
{/if}

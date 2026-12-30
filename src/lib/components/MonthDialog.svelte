<script lang="ts">
  import { save } from "@tauri-apps/plugin-dialog";
  import { tick } from "svelte";
  import { Button } from "$lib/components/ui/button";
  import { api, type Report } from "../api";
  import { isoDay, monthName } from "../format";
  import { shop } from "../store.svelte";
  import Icon from "./Icon.svelte";
  import Modal from "./Modal.svelte";
  import MonthSheet from "./MonthSheet.svelte";

  /** start: วันใดก็ได้ในเดือนที่จะเปิดดูก่อน */
  let { start, onclose }: { start: string; onclose: () => void } = $props();

  const today = isoDay();
  // svelte-ignore state_referenced_locally
  let from = $state(start.slice(0, 7) + "-01");
  let shown = $state.raw<{ from: string; to: string; report: Report } | null>(null);
  let error = $state("");
  let busy = $state(false);
  let saved = $state(false);

  const latest = $derived(from.slice(0, 7) >= today.slice(0, 7));

  $effect(() => {
    const first = from;
    const [year, month] = first.split("-").map(Number) as [number, number];
    const last = isoDay(0, new Date(year, month, 0));
    const to = last > today ? today : last;
    api.report(first, to).then(
      (report) => {
        if (first === from) shown = { from: first, to, report };
      },
      (e) => (error = String(e)),
    );
  });

  function move(step: number) {
    const [year, month] = from.split("-").map(Number) as [number, number];
    from = isoDay(0, new Date(year, month - 1 + step, 1));
    saved = false;
    error = "";
  }

  async function savePdf() {
    if (busy || !shown) return;
    const sheet = shown;
    busy = true;
    error = "";
    saved = false;
    try {
      const [year, month] = sheet.from.split("-");
      const path = await save({
        defaultPath: `สรุปยอดขาย-${Number(year) + 543}-${month}.pdf`,
        filters: [{ name: "PDF", extensions: ["pdf"] }],
      });
      if (!path) return;
      shop.sheet = sheet;
      await tick();
      await document.fonts.ready;
      await api.savePdf(path);
      saved = true;
    } catch (e) {
      error = String(e);
    } finally {
      shop.sheet = null;
      busy = false;
    }
  }
</script>

<Modal title="สรุปรายเดือน" width="46rem" {onclose}>
  <div class="flex items-center gap-2">
    <Button variant="outline" size="icon" aria-label="เดือนก่อน" disabled={busy} onclick={() => move(-1)}>
      <Icon name="previous" />
    </Button>
    <div class="min-w-44 text-center text-lg font-semibold" aria-live="polite">{monthName(from)}</div>
    <Button variant="outline" size="icon" aria-label="เดือนถัดไป" disabled={busy || latest} onclick={() => move(1)}>
      <Icon name="next" />
    </Button>
    <div class="ml-auto flex gap-2">
      {#if saved}
        <Button variant="outline" onclick={() => api.openPdf().catch((e) => (error = String(e)))}>เปิดไฟล์</Button>
      {/if}
      <Button data-autofocus disabled={busy || shown?.from !== from} onclick={savePdf}>
        <Icon name={saved ? "check" : "pdf"} />{saved ? "บันทึกแล้ว" : "บันทึก PDF"}
      </Button>
    </div>
  </div>
  {#if error}<p class="mt-3 rounded-lg bg-destructive/10 px-4 py-3 text-destructive" role="alert">{error}</p>{/if}
  {#if shown && shop.settings}
    <div class="mt-4 overflow-hidden rounded-lg border border-border">
      <div style="zoom: 0.86"><MonthSheet {...shown} settings={shop.settings} /></div>
    </div>
  {/if}
</Modal>

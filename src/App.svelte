<script lang="ts">
  import { Badge } from "$lib/components/ui/badge";
  import Icon from "./lib/components/Icon.svelte";
  import PrintJob from "./lib/components/PrintJob.svelte";
  import { date } from "./lib/format";
  import { shop, till, type Screen } from "./lib/store.svelte";
  import Bills from "./screens/Bills.svelte";
  import Debts from "./screens/Debts.svelte";
  import Products from "./screens/Products.svelte";
  import Reports from "./screens/Reports.svelte";
  import Sell from "./screens/Sell.svelte";
  import SettingsScreen from "./screens/Settings.svelte";
  import Stock from "./screens/Stock.svelte";

  const nav: { id: Screen; label: string }[] = [
    { id: "sell", label: "ขายสินค้า" },
    { id: "products", label: "สินค้า" },
    { id: "stock", label: "สต็อก" },
    { id: "bills", label: "บิล" },
    { id: "debts", label: "ค้างจ่าย" },
    { id: "reports", label: "สรุปยอดขาย" },
    { id: "settings", label: "ตั้งค่า" },
  ];

  const loading = shop.load();
  const systemDark = window.matchMedia("(prefers-color-scheme: dark)");
  let dark = $state(systemDark.matches);
  systemDark.addEventListener("change", (e) => (dark = e.matches));

  $effect(() => {
    const theme = shop.settings?.theme ?? "light";
    document.documentElement.classList.toggle("dark", theme === "dark" || (theme === "system" && dark));
  });

  const clockFormat = new Intl.DateTimeFormat("th-TH", { dateStyle: "long", timeStyle: "short" });
  let now = $state(new Date());
  $effect(() => {
    const timer = setInterval(() => (now = new Date()), 5000);
    return () => clearInterval(timer);
  });

  /** ปุ่มของเบราว์เซอร์ที่โหลดหน้าใหม่หรือเปิดหน้าช่วยเหลือ ถ้าปล่อยไว้บิลที่ค้างอยู่จะหาย */
  function guard(event: KeyboardEvent) {
    const reload = event.key === "F5" || ((event.ctrlKey || event.metaKey) && event.code === "KeyR");
    if (reload || event.key === "F1") event.preventDefault();
  }

  function menu(event: MouseEvent) {
    const typing = event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement;
    if (!typing) event.preventDefault();
  }
</script>

<svelte:window onkeydown={guard} oncontextmenu={menu} />

<div id="shell" class="flex h-full flex-col">
  <nav class="flex h-14 shrink-0 items-center gap-1 bg-bar px-2.5 text-white" aria-label="เมนูหลัก">
    {#each nav as item (item.id)}
      <button
        class={[
          "flex h-10 items-center gap-2 rounded-md px-4 text-lg font-semibold focus-visible:outline-white transition-colors max-[1100px]:px-2.5 max-[1100px]:text-base",
          shop.screen === item.id ? "bg-white/25" : "hover:bg-white/10",
        ]}
        aria-current={shop.screen === item.id ? "page" : undefined}
        onclick={() => (shop.screen = item.id)}
      >
        <Icon name={item.id} />
        {item.label}
        {#if item.id === "stock" && shop.lowCount > 0}
          <Badge class="bg-col-code px-1.5 text-foreground" title="สินค้าใกล้หมด {shop.lowCount} รายการ">{shop.lowCount}</Badge>
        {:else if item.id === "debts" && shop.owingCount > 0}
          <Badge class="bg-col-code px-1.5 text-foreground" title="ยังไม่จ่าย {shop.owingCount} คน">{shop.owingCount}</Badge>
        {:else if item.id === "sell" && till.lines.length > 0 && shop.screen !== "sell"}
          <Badge class="bg-col-code px-1.5 text-foreground" title="มีบิลค้างอยู่ {till.lines.length} รายการ">{till.lines.length}</Badge>
        {/if}
      </button>
    {/each}
    {#if shop.demo}
      <button
        class="ml-auto h-10 rounded-md bg-[#ffdf9b] px-4 font-semibold whitespace-nowrap text-[#10233b] hover:bg-[#ffd27a] focus-visible:outline-white disabled:opacity-60"
        title="ข้อมูลที่ลองไว้จะถูกลบ ข้อมูลร้านจริงยังอยู่ครบ"
        disabled={shop.switching}
        onclick={() => shop.switchShop(false)}>ออกจากร้านตัวอย่าง</button
      >
    {/if}
  </nav>

  <main class="min-h-0 flex-1">
    {#await loading then}
      {#key shop.demo}
        {#if shop.screen === "sell"}<Sell />
        {:else if shop.screen === "products"}<Products />
        {:else if shop.screen === "stock"}<Stock />
        {:else if shop.screen === "bills"}<Bills />
        {:else if shop.screen === "debts"}<Debts />
        {:else if shop.screen === "reports"}<Reports />
        {:else}<SettingsScreen />{/if}
      {/key}
    {:catch error}
      <p class="m-8 rounded-xl bg-destructive/10 p-6 text-destructive" role="alert">{error}</p>
    {/await}
  </main>

  <footer class="flex h-8 shrink-0 items-center divide-x divide-border border-t border-border bg-card text-sm text-muted-foreground">
    <span class="px-4 font-semibold text-foreground">{shop.settings?.shop_name ?? ""}</span>
    <span class="px-4">{clockFormat.format(now)}</span>
    <span class="px-4">{shop.demo ? "ข้อมูลตัวอย่าง ไม่ใช่ข้อมูลร้านจริง" : shop.lastBackup ? `สำรองข้อมูลล่าสุด ${date(shop.lastBackup)}` : "ยังไม่ได้สำรองข้อมูล"}</span>
  </footer>

  <div class="pointer-events-none fixed bottom-12 left-1/2 z-50 flex -translate-x-1/2 flex-col items-center gap-2" aria-live="polite">
    {#each shop.toasts as toast (toast.id)}
      <div class="rounded-xl px-5 py-3 font-medium shadow-lg {toast.bad ? 'bg-destructive text-background' : 'bg-foreground text-background'}">
        {toast.text}
      </div>
    {/each}
  </div>
</div>
<PrintJob />

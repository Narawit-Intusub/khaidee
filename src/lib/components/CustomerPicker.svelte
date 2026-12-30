<script lang="ts">
  import { Input } from "$lib/components/ui/input";
  import { api, type Customer } from "../api";
  import { baht } from "../format";
  import { shop } from "../store.svelte";
  import Icon from "./Icon.svelte";
  import Modal from "./Modal.svelte";

  let { onpick, onclose }: { onpick: (customer: Customer) => void; onclose: () => void } = $props();

  let search = $state("");
  let picked = $state(0);
  let error = $state("");
  let busy = $state(false);

  const text = $derived(search.trim());
  const matches = $derived(
    shop.customers.filter((c) => c.active && (c.name.toLowerCase().includes(text.toLowerCase()) || c.phone.includes(text))),
  );
  /** ชื่อที่พิมพ์ยังไม่มีในรายชื่อ จึงเสนอให้เพิ่มเป็นตัวเลือกสุดท้าย */
  const canAdd = $derived(text !== "" && !matches.some((c) => c.name === text));

  $effect(() => {
    void text;
    picked = 0;
  });

  function pick(customer: Customer) {
    onpick(customer);
    onclose();
  }

  async function add() {
    if (busy) return;
    busy = true;
    try {
      const customer = await api.createCustomer(text, "");
      await shop.reload();
      pick(customer);
    } catch (e) {
      error = String(e);
    }
    busy = false;
  }

  function keydown(event: KeyboardEvent) {
    const last = matches.length - (canAdd ? 0 : 1);
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      picked = Math.max(0, Math.min(last, picked + (event.key === "ArrowDown" ? 1 : -1)));
    } else if (event.key === "Enter" && !event.repeat) {
      event.preventDefault();
      const customer = matches[picked];
      if (customer) pick(customer);
      else if (canAdd) void add();
    }
  }

  const follow = (active: boolean) => (row: HTMLElement) => {
    if (active) row.scrollIntoView({ block: "nearest" });
  };
</script>

<Modal title="ใครเซ็นไว้" width="28rem" {onclose}>
  <Input
    id="customer-search"
    class="text-lg"
    bind:value={search}
    onkeydown={keydown}
    placeholder="พิมพ์ชื่อเพื่อค้นหา หรือเพิ่มคนใหม่"
    aria-label="ชื่อลูกค้า"
    maxlength={60}
    autocomplete="off"
    data-autofocus
  />
  <ul class="mt-3 max-h-[46vh] min-h-40 overflow-y-auto rounded-lg border border-border">
    {#each matches as customer, index (customer.id)}
      <li {@attach follow(index === picked)}>
        <button
          class={[
            "flex min-h-12 w-full items-center gap-3 px-4 text-left text-lg",
            index === picked ? "bg-primary text-primary-foreground" : "hover:bg-accent",
          ]}
          onclick={() => pick(customer)}
        >
          <span class="min-w-0 flex-1 truncate font-semibold">{customer.name}</span>
          <span class="text-base opacity-85">{customer.balance > 0 ? `ค้าง ${baht(customer.balance)}` : "ไม่ค้าง"}</span>
        </button>
      </li>
    {/each}
    {#if canAdd}
      <li {@attach follow(picked === matches.length)}>
        <button
          class={[
            "flex min-h-12 w-full items-center gap-2 px-4 text-left text-lg",
            picked === matches.length ? "bg-primary text-primary-foreground" : "text-primary hover:bg-accent",
          ]}
          disabled={busy}
          onclick={add}
        >
          <Icon name="plus" /><span class="truncate">เพิ่มคนใหม่ "{text}"</span>
        </button>
      </li>
    {:else if matches.length === 0}
      <li class="px-4 py-12 text-center text-muted-foreground">ยังไม่มีรายชื่อ พิมพ์ชื่อเพื่อเพิ่มคนแรก</li>
    {/if}
  </ul>
  {#if error}<p class="mt-3 rounded-lg bg-destructive/10 px-4 py-3 text-destructive" role="alert">{error}</p>{/if}
</Modal>

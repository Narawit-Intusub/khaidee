<script lang="ts">
  import type { HTMLInputAttributes } from "svelte/elements";
  import { Input } from "$lib/components/ui/input";
  import * as Popover from "$lib/components/ui/popover";

  let {
    value = $bindable(),
    options,
    id,
    ...rest
  }: { value: string; options: string[]; id: string } & Omit<
    HTMLInputAttributes,
    "value" | "type" | "files" | "id"
  > = $props();

  let box = $state<HTMLInputElement | null>(null);
  let open = $state(false);
  let picked = $state(-1);

  // เลือกไว้แล้วกดเปิดอีกครั้ง ต้องเห็นตัวเลือกอื่นด้วย
  const text = $derived(value.trim().toLowerCase());
  const shown = $derived(
    options.some((o) => o.toLowerCase() === text) ? options : options.filter((o) => o.toLowerCase().includes(text)),
  );
  const listed = $derived(open && shown.length > 0);

  function show() {
    open = true;
    picked = -1;
  }

  function pick(option: string) {
    value = option;
    open = false;
  }

  function keydown(event: KeyboardEvent) {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      if (!listed) return show();
      const step = event.key === "ArrowDown" ? 1 : -1;
      picked = Math.max(0, Math.min(shown.length - 1, picked + step));
    } else if (event.key === "Enter" && listed && shown[picked] !== undefined) {
      event.preventDefault();
      pick(shown[picked]!);
    }
  }

  const follow = (active: boolean) => (row: HTMLElement) => {
    if (active) row.scrollIntoView({ block: "nearest" });
  };
</script>

<Input
  {...rest}
  {id}
  bind:ref={box}
  bind:value
  role="combobox"
  aria-expanded={listed}
  aria-controls="{id}-list"
  aria-autocomplete="list"
  autocomplete="off"
  onclick={show}
  oninput={show}
  onkeydown={keydown}
  onblur={() => (open = false)}
/>
<Popover.Root bind:open={() => listed, (next) => (open = next)}>
  <!-- เคอร์เซอร์อยู่ในช่องพิมพ์ตลอด รายการเป็นแค่ตัวช่วย -->
  <Popover.Content
    customAnchor={box}
    align="start"
    trapFocus={false}
    interactOutsideBehavior="ignore"
    onOpenAutoFocus={(e) => e.preventDefault()}
    onCloseAutoFocus={(e) => e.preventDefault()}
    class="max-h-64 w-(--bits-popover-anchor-width) gap-0 overflow-y-auto p-1 text-base"
  >
    <div id="{id}-list" role="listbox">
      {#each shown as option, index (option)}
        <button
          type="button"
          role="option"
          tabindex="-1"
          aria-selected={index === picked}
          class={[
            "block min-h-10 w-full truncate rounded-sm px-3 text-left",
            index === picked ? "bg-primary text-primary-foreground" : "hover:bg-accent",
          ]}
          onpointerdown={(e) => e.preventDefault()}
          onclick={() => pick(option)}
          {@attach follow(index === picked)}>{option}</button
        >
      {/each}
    </div>
  </Popover.Content>
</Popover.Root>

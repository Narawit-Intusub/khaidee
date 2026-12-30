<script lang="ts">
  import { Input } from "$lib/components/ui/input";
  import { untrack } from "svelte";
  import type { HTMLInputAttributes } from "svelte/elements";
  import { editable, parseScaled } from "../format";
  import { amount, only } from "../typing";

  let {
    value = $bindable(),
    digits = 2,
    suffix = "",
    onvalue,
    quiet = false,
    class: extra = "",
    ...rest
  }: {
    /** จำนวนเต็มในหน่วยย่อย (สตางค์ หรือ 1/1000) หรือ null ถ้ายังไม่ถูกต้อง */
    value: number | null;
    digits?: number;
    suffix?: string;
    onvalue?: (value: number | null) => void;
    /** ไม่แสดงข้อความเตือนใต้ช่อง ใช้เมื่อที่จำกัด ขอบช่องยังเป็นสีแดง */
    quiet?: boolean;
  } & Omit<HTMLInputAttributes, "value" | "type" | "files" | "style"> = $props();

  let text = $state(untrack(() => editable(value, digits)));

  // ค่าถูกเปลี่ยนจากข้างนอก เช่น กดปุ่มแบงก์ลัด
  $effect(() => {
    const next = value;
    if (parseScaled(untrack(() => text), digits) !== next) text = editable(next, digits);
  });

  function input(event: Event & { currentTarget: HTMLInputElement }) {
    text = event.currentTarget.value;
    value = parseScaled(text, digits);
    onvalue?.(value);
  }
</script>

<span class="relative block">
  <Input
    {...rest}
    {@attach only(amount(digits))}
    class="text-right {extra}"
    style={suffix ? `padding-right: ${suffix.length * 0.55 + 1.6}rem` : undefined}
    inputmode="decimal"
    autocomplete="off"
    value={text}
    oninput={input}
    onfocus={(e) => e.currentTarget.select()}
    aria-invalid={text !== "" && value === null}
  />
  {#if suffix}
    <span class="pointer-events-none absolute inset-y-0 right-3 flex items-center text-muted-foreground">{suffix}</span>
  {/if}
</span>
{#if !quiet && text !== "" && value === null}
  <span class="mt-1 block text-sm text-destructive">
    {digits ? `ใส่ตัวเลข ทศนิยมไม่เกิน ${digits} ตำแหน่ง` : "ใส่จำนวนเต็ม"}
  </span>
{/if}

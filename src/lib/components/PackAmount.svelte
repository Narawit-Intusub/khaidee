<script lang="ts">
  import { untrack } from "svelte";
  import NumberField from "./NumberField.svelte";

  let {
    id,
    value = $bindable(),
    size,
    packUnit,
    unit,
    autofocus = false,
  }: {
    id: string;
    /** จำนวนรวมเป็นหน่วยย่อย (1/1000) หรือ null ถ้ายังใส่ไม่ครบ */
    value: number | null;
    /** จำนวนชิ้นใน 1 กล่อง */
    size: number | null;
    packUnit: string;
    unit: string;
    autofocus?: boolean;
  } = $props();

  // ค่าเดิมที่เป็นชิ้นล้วน แสดงเป็นกล่องกับเศษ
  const start = untrack(() => {
    if (value === null) return { packs: null, loose: 0 };
    const packs = size ? Math.floor(value / (size * 1000)) : 0;
    return { packs, loose: value - packs * (size ?? 0) * 1000 };
  });
  let packs = $state<number | null>(start.packs);
  let loose = $state<number | null>(start.loose);

  $effect(() => {
    value = packs === null || loose === null || !size ? null : packs * size * 1000 + loose;
  });
</script>

<div class="flex items-start gap-2">
  <div class="min-w-0 flex-1">
    <NumberField
      {id}
      bind:value={packs}
      digits={0}
      suffix={packUnit}
      aria-label="จำนวน{packUnit}"
      data-autofocus={autofocus || undefined}
    />
  </div>
  <span class="pt-3 text-muted-foreground">กับ</span>
  <div class="min-w-0 flex-1">
    <NumberField id="{id}-loose" bind:value={loose} digits={3} suffix={unit} aria-label="เศษเป็น{unit}" />
  </div>
</div>

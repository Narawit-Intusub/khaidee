<script lang="ts">
  import { parseDate } from "@internationalized/date";
  import { Button } from "$lib/components/ui/button";
  import { Calendar } from "$lib/components/ui/calendar";
  import * as Popover from "$lib/components/ui/popover";
  import { date, isoDay } from "../format";
  import Icon from "./Icon.svelte";

  let { value, label, onpick }: { value: string; label: string; onpick: (day: string) => void } = $props();

  let open = $state(false);
  let content = $state<HTMLElement | null>(null);
  const today = isoDay();

  function pick(day: string) {
    open = false;
    onpick(day);
  }

  /** เริ่มที่วันที่เลือกอยู่ จะได้ใช้ปุ่มลูกศรต่อได้เลย ปฏิทินวาดซ้ำหลังเปิด จึงต้องรอเฟรมถัดไป */
  function focusDay(event: Event) {
    event.preventDefault();
    requestAnimationFrame(() => content?.querySelector<HTMLElement>("[data-bits-day][data-selected]")?.focus());
  }
</script>

<Popover.Root bind:open>
  <Popover.Trigger>
    {#snippet child({ props })}
      <Button {...props} variant="outline" class="h-10 font-normal" aria-label="{label} {date(value)}">
        <Icon name="calendar" />{date(value)}
      </Button>
    {/snippet}
  </Popover.Trigger>
  <Popover.Content bind:ref={content} onOpenAutoFocus={focusDay} class="w-auto gap-0 p-0" align="end">
    <!-- เลือกวันเดิมซ้ำแล้วคงวันนั้นไว้ และเลือกวันในอนาคตไม่ได้เพราะยังไม่มีบิล -->
    <Calendar
      type="single"
      locale="th-TH"
      preventDeselect
      weekdayFormat="narrow"
      maxValue={parseDate(today)}
      bind:value={() => parseDate(value), (day) => day && pick(day.toString())}
    />
    <div class="border-t p-2">
      <Button variant="ghost" size="sm" class="w-full text-primary" onclick={() => pick(today)}>วันนี้</Button>
    </div>
  </Popover.Content>
</Popover.Root>

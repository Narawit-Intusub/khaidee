<script lang="ts">
  import { baht } from "../format";
  import Modal from "./Modal.svelte";
  import NumberField from "./NumberField.svelte";

  let {
    title,
    label,
    suffix,
    digits,
    initial,
    percentOf,
    allowZero = false,
    onconfirm,
    onclose,
  }: {
    title: string;
    label: string;
    suffix: string;
    digits: number;
    initial: number | null;
    /** ถ้าระบุ จะมีปุ่มลัดเป็นเปอร์เซ็นต์ของยอดนี้ */
    percentOf?: number;
    allowZero?: boolean;
    onconfirm: (value: number) => void;
    onclose: () => void;
  } = $props();

  // svelte-ignore state_referenced_locally
  let value = $state(initial);
  const result = $derived(value ?? (allowZero ? 0 : null));
  const valid = $derived(
    result !== null &&
      (allowZero || result > 0) &&
      (percentOf === undefined || result <= percentOf),
  );

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!valid || result === null) return;
    onconfirm(result);
    onclose();
  }
</script>

<Modal {title} width="24rem" {onclose}>
  <form onsubmit={submit}>
    <label class="label" for="amount">{label}</label>
    <NumberField id="amount" bind:value {digits} {suffix} class="text-2xl font-semibold" data-autofocus />
    {#if percentOf !== undefined}
      <div class="mt-3 flex flex-wrap gap-2">
        {#each [5, 10, 15, 20] as percent (percent)}
          <button
            type="button"
            class="chip"
            onclick={() => (value = Math.round((percentOf * percent) / 100))}>{percent}%</button
          >
        {/each}
        <button type="button" class="chip" onclick={() => (value = 0)}>ไม่ลด</button>
      </div>
      {#if result !== null && result > percentOf}
        <p class="mt-2 text-sm text-danger">ลดได้ไม่เกิน {baht(percentOf)} บาท</p>
      {/if}
    {/if}
    <button class="btn btn-primary mt-5 w-full" disabled={!valid}>ตกลง</button>
  </form>
</Modal>

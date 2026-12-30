<script lang="ts">
  import Modal from "./Modal.svelte";
  import NumberField from "./NumberField.svelte";

  let { onconfirm, onclose }: { onconfirm: (price: number, name: string) => void; onclose: () => void } = $props();

  let price = $state<number | null>(null);
  let name = $state("");

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!price) return;
    onconfirm(price, name.trim());
    onclose();
  }
</script>

<Modal title="ของไม่มีบาร์โค้ด" width="24rem" {onclose}>
  <form onsubmit={submit}>
    <label class="label" for="open-price">ราคาต่อชิ้น</label>
    <NumberField id="open-price" bind:value={price} suffix="บาท" class="text-2xl font-semibold" data-autofocus />
    <label class="label mt-4" for="open-name">ชื่อบนใบเสร็จ (ไม่ใส่ก็ได้)</label>
    <input id="open-name" class="field" bind:value={name} placeholder="เช่น น้ำแข็ง" maxlength="60" autocomplete="off" />
    <button class="btn btn-primary mt-5 w-full" disabled={!price}>เพิ่มลงบิล</button>
  </form>
</Modal>

<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Input } from "$lib/components/ui/input";
  import { Label } from "$lib/components/ui/label";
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
    <Label class="mb-2" for="open-price">ราคาต่อชิ้น</Label>
    <NumberField id="open-price" bind:value={price} suffix="บาท" class="text-2xl font-semibold" data-autofocus />
    <Label class="mb-2 mt-4" for="open-name">ชื่อบนใบเสร็จ (ไม่ใส่ก็ได้)</Label>
    <Input id="open-name" bind:value={name} placeholder="เช่น น้ำแข็ง" maxlength={60} autocomplete="off" />
    <Button type="submit" class="mt-5 w-full" disabled={!price}>เพิ่มลงบิล</Button>
  </form>
</Modal>

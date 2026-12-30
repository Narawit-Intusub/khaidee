<script lang="ts" module>
  const paths = {
    sell: "M3 5h2l2.2 10.2a1 1 0 0 0 1 .8h8.9a1 1 0 0 0 1-.8L20 8H6M9.5 20h.01M16.5 20h.01",
    products: "M12 3l8 4.5v9L12 21l-8-4.5v-9zM4 7.5l8 4.5 8-4.5M12 12v9",
    stock: "M4 20V9l8-5 8 5v11M8 20v-7h8v7M8 16.5h8",
    bills: "M6 3h12v18l-2.4-1.6L13.2 21l-2.4-1.6L8.4 21 6 19.4zM9.5 8h5M9.5 12h5",
    reports: "M4 20h16M7 16v-4M12 16V6M17 16V9",
    settings:
      "M4 7h9M17 7h3M4 17h3M11 17h9M15 9.2a2.2 2.2 0 1 0 0-4.4 2.2 2.2 0 0 0 0 4.4zM9 19.2a2.2 2.2 0 1 0 0-4.4 2.2 2.2 0 0 0 0 4.4z",
    debts: "M10 11.5a3.75 3.75 0 1 0 0-7.5 3.75 3.75 0 0 0 0 7.5M3 20c0-3.6 3.1-5.5 7-5.5M17.5 21.5a4.5 4.5 0 1 0 0-9 4.5 4.5 0 0 0 0 9M17.5 14.8V17l1.5 1",
    barcode: "M4 6v12M7.5 6v12M10.5 6v9M13.5 6v12M16.5 6v9M20 6v12M10.5 18h.01M16.5 18h.01",
    search: "M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM20 20l-4-4",
    plus: "M12 5v14M5 12h14",
    minus: "M5 12h14",
    close: "M6 6l12 12M18 6L6 18",
    trash: "M4 7h16M9 7V4h6v3M6.5 7l1 13h9l1-13M10 11v5M14 11v5",
    tag: "M4 4h7l9 9-7 7-9-9zM8 8h.01",
    print: "M7 9V4h10v5M7 17H4V9h16v8h-3M7 14h10v6H7z",
    warning: "M12 4l9 16H3zM12 10v4.5M12 17.2h.01",
    save: "M5 4h11l3 3v13H5zM8 4v5h7V4M8 20v-6h8v6",
    back: "M9 7L4 12l5 5M4 12h11a5 5 0 0 1 0 10",
    check: "M5 12.5l4.5 4.5L19 7.5",
    edit: "M4 20h4L19 9l-4-4L4 16zM13 7l4 4",
    history: "M4 12a8 8 0 1 0 2.5-5.8M4 4v4h4M12 8v4.5l3 1.8",
  };
  export type IconName = keyof typeof paths;
</script>

<script lang="ts">
  let { name, size = 22 }: { name: IconName; size?: number } = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="1.8"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
  class="shrink-0"><path d={paths[name]} /></svg
>

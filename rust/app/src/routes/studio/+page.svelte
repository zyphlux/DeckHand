<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";

  onMount(() => {
    const cur = new URLSearchParams(window.location.search);
    const next = new URLSearchParams();
    const section = cur.get("section");

    if (section === "scenes" || section === "actions") {
      next.set("view", `automate/${section}`);
    } else if (section === "phones") {
      next.set("view", "devices/bluetooth");
    } else if (
      section === "audio" ||
      section === "displays" ||
      section === "bluetooth" ||
      section === "performance"
    ) {
      next.set("view", `devices/${section}`);
    } else {
      next.set("view", "devices");
    }

    for (const key of ["mock", "theme", "lang"]) {
      const val = cur.get(key);
      if (val !== null) next.set(key, val);
    }

    void goto(`/?${next.toString()}`, { replaceState: true });
  });
</script>

<svelte:head>
  <title>DeckHand</title>
</svelte:head>

import { invoke } from "@tauri-apps/api/core";

document.getElementById("btn")?.addEventListener("click", async () => {
  const out = document.getElementById("out");
  try {
    const res = await invoke("greet", { name: "Tauri" });
    out.textContent = res;
  } catch (e) {
    out.textContent = String(e);
  }
});

import { mount } from "svelte";
import App from "./App.svelte";
import { startI18n } from "@/lib/i18n";

const app = mount(App, {
  target: document.getElementById("app")!,
});

// AeroRush Cast: Korean interface (lib/i18n.ts)
startI18n(document.body);

export default app;

import { mount } from "svelte";
import App from "./App.svelte";
import { desktop } from "./lib/backend";
import "./styles.css";
import "./refresh.css";
import { installPointerFocus } from "./lib/pointer-focus";
import { restoreLook } from "./lib/saved-look";

installPointerFocus();
restoreLook(document.documentElement);

const navigation = performance.getEntriesByType("navigation")[0] as
  | PerformanceNavigationTiming
  | undefined;
mount(App, {
  target: document.getElementById("app")!,
  props: { showLaunchSplash: desktop && navigation?.type !== "reload" },
});

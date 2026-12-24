import { defineConfig } from "@playwright/test";

// Sitenin ekran görüntülerini alır (docs/ekran). Tek uygulama penceresi paylaşıldığı için
// adımlar sırayla, tek işçiyle çalışır.
export default defineConfig({
  testDir: ".",
  testMatch: "*.spec.ts",
  fullyParallel: false,
  workers: 1,
  retries: 0,
  timeout: 240_000,
  expect: { timeout: 15_000 },
  reporter: [["list"]],
  outputDir: "../../src-tauri/target/e2e/ekran-sonuc",
  use: { actionTimeout: 15_000 },
});

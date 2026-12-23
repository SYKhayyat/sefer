// The two globals the boot and the wasm transport hang on `globalThis`.
//
// `settingsipc.ts` puts the boot snapshot there before `main` is imported, so
// `settings.ts` can stay a synchronous view; and `WasmBackend` publishes its
// queue there once the engine worker is up, so the settings service shares the
// one worker instead of loading the module a second time. Both are optional:
// absent means "not booted yet", never a value.

export {};

declare global {
  // eslint-disable-next-line no-var
  var __ksavSettings: import("./settingsipc").SettingsBoot | undefined;
  // eslint-disable-next-line no-var
  var __ksavWasmAsk: ((name: string, input: string) => Promise<string>) | undefined;
}

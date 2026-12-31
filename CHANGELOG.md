# Changelog

release-please writes this file from the Conventional Commits on `master`;
do not edit it by hand. Versions follow semver and match the workspace
`version` in `Cargo.toml`, `apps/desktop/package.json` and
`apps/desktop/src-tauri/tauri.conf.json`.

## [1.6.2](https://github.com/wapenshaw/nuprint/compare/v1.6.1...v1.6.2) (2026-12-31)


### Bug Fixes

* **windows:** start without the visual c++ runtime ([36932f2](https://github.com/wapenshaw/nuprint/commit/36932f2dcf861ea99af36386f0a7f26d74c4ac2d))

## [1.6.1](https://github.com/wapenshaw/nuprint/compare/v1.6.0...v1.6.1) (2026-12-31)


### Bug Fixes

* **core:** report a log file that fails at startup ([71dc024](https://github.com/wapenshaw/nuprint/commit/71dc024ba33bf5b3da13d6fc690f8977b08019b6))
* **release:** include every licence in the packages ([735f0e9](https://github.com/wapenshaw/nuprint/commit/735f0e95e877f08b148758dcc1b267869f153b39))

## [1.6.0](https://github.com/wapenshaw/nuprint/compare/v1.5.0...v1.6.0) (2026-12-15)


### Features

* **desktop:** adopt fluent design with tabbed pages ([9baaff7](https://github.com/wapenshaw/nuprint/commit/9baaff70f4bdcf2b5a2ba7ffab33f072d700ae5c))
* **desktop:** showcase gpui and gpui-component features ([9ae62f6](https://github.com/wapenshaw/nuprint/commit/9ae62f62183d8ced096b8f77c48635024bf05989))


### Performance

* **core:** reuse print plans across copies and on retry ([a8b0967](https://github.com/wapenshaw/nuprint/commit/a8b0967f3db0adb00d8a9506cbf2eb003a38223b))
* **desktop:** coalesce queue refreshes and scale previews in place ([5afda86](https://github.com/wapenshaw/nuprint/commit/5afda86515adf06df9ee206e088021c12f655a51))
* **protocol:** build frames in place and decode without shifting ([3a396fe](https://github.com/wapenshaw/nuprint/commit/3a396fec392f9609512256eaad4ebace4baa01a1))
* **render:** avoid text copies and per-dot bitmap writes ([dc329d1](https://github.com/wapenshaw/nuprint/commit/dc329d1befea85ef6d274876d20838419635b638))


### Refactoring

* **cli:** look up the profile list once per command ([2d6657b](https://github.com/wapenshaw/nuprint/commit/2d6657b2b645bf1c4826cac3fbb4980c2a5cfa32))
* **core:** drop needless clones in previews, scans and profiles ([62c1c67](https://github.com/wapenshaw/nuprint/commit/62c1c675f85335b7b848dada2b89e386f7c25f08))

## [1.5.0](https://github.com/wapenshaw/nuprint/compare/v1.4.0...v1.5.0) (2026-12-14)


### Features

* **desktop:** replace the tauri and slint apps with a gpui app ([5121e10](https://github.com/wapenshaw/nuprint/commit/5121e106c2b46680fcdfe6964fdbe0e685757225))


### Bug Fixes

* **scripts:** refetch pdfium when its pinned build changes ([da53880](https://github.com/wapenshaw/nuprint/commit/da53880bc47082f925ad3a434d42293a09a27b39))

## [1.4.0](https://github.com/wapenshaw/nuprint/compare/v1.3.2...v1.4.0) (2026-11-01)


### Features

* **desktop:** leave a store install's updates and data to the store ([7d94ebf](https://github.com/wapenshaw/nuprint/commit/7d94ebfda4020a2bb6432673e3907f5bd8357179))

## [1.3.2](https://github.com/wapenshaw/nuprint/compare/v1.3.1...v1.3.2) (2026-11-01)


### Bug Fixes

* **render:** add a black patch to the test strip, thanks u/jatingargiitk ([74806f1](https://github.com/wapenshaw/nuprint/commit/74806f1dc000460cf1a494f55acaf2b162433bc0))

## [1.3.1](https://github.com/wapenshaw/nuprint/compare/v1.3.0...v1.3.1) (2026-10-31)


### Bug Fixes

* **transport:** tell old bluez users their system is not supported ([787ef0b](https://github.com/wapenshaw/nuprint/commit/787ef0b8e4d8818ea7fd99642d40e4b2fa012d5d))

## [1.3.0](https://github.com/wapenshaw/nuprint/compare/v1.2.1...v1.3.0) (2026-10-31)


### Features

* **linux:** add appstream metadata to the packages ([b13abe8](https://github.com/wapenshaw/nuprint/commit/b13abe8b7a61b048a19a534badddd5dbf954cb3a))
* **linux:** ship an rpm and appimages ([0782b96](https://github.com/wapenshaw/nuprint/commit/0782b96a30f8b1603f02dfb39daca5b6e10ccea8))

## [1.2.1](https://github.com/wapenshaw/nuprint/compare/v1.2.0...v1.2.1) (2026-10-31)


### Bug Fixes

* **transport:** connect and disconnect over le on linux ([7940366](https://github.com/wapenshaw/nuprint/commit/794036672b0e22f89a64a5536e6d703e38e5bfeb))

## [1.2.0](https://github.com/wapenshaw/nuprint/compare/v1.1.0...v1.2.0) (2026-10-31)


### Features

* **profiles:** mark the sc03h verified on linux ([7c485db](https://github.com/wapenshaw/nuprint/commit/7c485dba916d1ca57cda50299cfe7f63134b187e))
* **slint:** add the pink accent and the little printer logo ([9a878c8](https://github.com/wapenshaw/nuprint/commit/9a878c8765c6b33a6dc76ee9bfda0ec83568d4bf))
* **tauri:** make the pink little printer the app's look ([5748168](https://github.com/wapenshaw/nuprint/commit/5748168662ae59715be29ad395fdc0fdf0281d01))

## [1.1.0](https://github.com/wapenshaw/nuprint/compare/v1.0.1...v1.1.0) (2026-10-29)


### Features

* **core:** describe newer releases for the update check ([63240ef](https://github.com/wapenshaw/nuprint/commit/63240ef519eb61cde9cff7285c929d041bc354ba))
* **core:** guard job dispatch during update installation ([d2cd283](https://github.com/wapenshaw/nuprint/commit/d2cd283dd1d36244fa33845f7a9a2b4b982dece5))
* **slint:** check and install version-bound signed updates ([ab9f236](https://github.com/wapenshaw/nuprint/commit/ab9f236855381184ad4f7aa68e5057fc82e354ab))
* **tauri:** check and install signed updates ([d490585](https://github.com/wapenshaw/nuprint/commit/d4905854bc9f6904aad75e4df782ae15afcaa045))

## [1.0.1](https://github.com/wapenshaw/nuprint/compare/v1.0.0...v1.0.1) (2026-10-29)


### Bug Fixes

* **core:** back up the store from sqlite before upgrading it ([3dc8726](https://github.com/wapenshaw/nuprint/commit/3dc87260fbc445c1a5775b3596612c9b7fdcb496))
* **core:** keep connection checks from undoing printer changes ([32a6ba3](https://github.com/wapenshaw/nuprint/commit/32a6ba346a8724fbd2a8e1301bfde3f012687f5c))
* **core:** keep logging after a panic poisoned the log ring ([f0e80ca](https://github.com/wapenshaw/nuprint/commit/f0e80ca685133a56c782acbb7b94005de563c536))
* **core:** keep printer names out of redacted diagnostics ([5a06aa4](https://github.com/wapenshaw/nuprint/commit/5a06aa43c13d9c7c2449a4bc5a82e80cca04d26c))
* **core:** publish edited profiles only after they are saved ([a73f920](https://github.com/wapenshaw/nuprint/commit/a73f9203e7f92370f0da0dbfeb8e572b4fcd154a))
* **core:** recover the pdf engine lock after a panic ([0236534](https://github.com/wapenshaw/nuprint/commit/023653492159367e3dc6101fefa6be6cef6f0729))
* **core:** refuse profile sizes and waits that cannot print ([4a86b47](https://github.com/wapenshaw/nuprint/commit/4a86b4766baa1f7472e7d867aa5c3ce5e9f8aaa6))
* **core:** remove print data of jobs that were never saved ([bd25026](https://github.com/wapenshaw/nuprint/commit/bd25026d37b1c1b388694022c0eb9ab8cfadc688))
* **core:** report lines the log file lost in the in-memory log ([1b9320b](https://github.com/wapenshaw/nuprint/commit/1b9320b2d34e491ba244b3faf2420996bfb33a94))
* **core:** stop a stalled log write from hanging exit ([89ed191](https://github.com/wapenshaw/nuprint/commit/89ed191af7e9b467308d9e51370a6cec659f3bbd))
* **core:** stop the queue when the dispatcher fails ([76f63df](https://github.com/wapenshaw/nuprint/commit/76f63dfc32b5de7721896a65c983f6f472149baa))
* **core:** warn about paper only once print data may have arrived ([3e06eae](https://github.com/wapenshaw/nuprint/commit/3e06eae9ba98c1ed8c256d5482c71740428297a4))
* **desktop:** show log lines that arrive out of order in sequence ([2128ee9](https://github.com/wapenshaw/nuprint/commit/2128ee9b15e55abc0fa0834c455fffd2e736ccbb))
* recover the log writer and ble device locks after a panic ([273bbe1](https://github.com/wapenshaw/nuprint/commit/273bbe148cbd47d492e207c5a594d354188f2037))
* **slint:** keep log lines that arrive out of order ([1760772](https://github.com/wapenshaw/nuprint/commit/17607729cad1433b7080e60ebe6fe7cf09f0cf95))
* **slint:** keep the newest log lines when a burst waits for the ui ([92386e2](https://github.com/wapenshaw/nuprint/commit/92386e2b2a8f95cf687901394a705eaa8ad9289f))
* **slint:** let the settings pages and code boxes scroll ([56ede33](https://github.com/wapenshaw/nuprint/commit/56ede3330751a8edc7490656099140426f45542e))
* **slint:** reload profiles when printers change ([b96e1cc](https://github.com/wapenshaw/nuprint/commit/b96e1cc12dd20b5f42f16e6eddbbdf1d08b0bf11))
* **slint:** use gtk file dialogs so the workspace builds on linux ([1937066](https://github.com/wapenshaw/nuprint/commit/19370662c4bc5c6b4645c226790840a66c595cab))
* **transport:** disconnect when a connection attempt is cancelled ([d854921](https://github.com/wapenshaw/nuprint/commit/d854921b554ae834363eecc313db55bb0a019283))
* **transport:** restart a silent scan despite connection events ([1411aa1](https://github.com/wapenshaw/nuprint/commit/1411aa1c023b564f3e972a56d7cf0abd6b555c6d))
* **transport:** restart a windows scan that hears nothing ([a825729](https://github.com/wapenshaw/nuprint/commit/a82572931c6e51bb04f7bef347df5693a3e93b05))


### Performance

* **core:** bound preview rendering to one active and one pending ([a0a16bd](https://github.com/wapenshaw/nuprint/commit/a0a16bd8575f910d91fe930ec353bbfde6892f23))
* **core:** keep the log file open and write it from a bounded buffer ([c9ff541](https://github.com/wapenshaw/nuprint/commit/c9ff541038b6fadf4696bd32673f82ce080b847a))
* **core:** load queue pages in one query ([5b8a4d6](https://github.com/wapenshaw/nuprint/commit/5b8a4d6ec9c2b4e0ed55557b07bba45075c7e5fa))
* **core:** queue a preview without copying its pages ([18478a4](https://github.com/wapenshaw/nuprint/commit/18478a4a55100fd6f2e23febf3009b46d2d556e8))
* **core:** read and write user files on blocking threads ([39a5d0c](https://github.com/wapenshaw/nuprint/commit/39a5d0c59f87cd5a463326b128e5d19d7753bf0e))
* **protocol:** encode iprint jobs without a buffer per row ([b0a35f9](https://github.com/wapenshaw/nuprint/commit/b0a35f9b473e00acbc3f8526ce6ade73befe5058))
* **render:** composite eight-bit pictures without an rgba copy ([0a0117b](https://github.com/wapenshaw/nuprint/commit/0a0117bd188a3bafaf496152cea41f29cbed332b))
* **slint:** append log lines instead of rebuilding the log ([75ca51c](https://github.com/wapenshaw/nuprint/commit/75ca51c48733ea04ef9f3a43be2e2c4b9f1ddca1))
* **slint:** reload printers and jobs off the ui thread ([7e660aa](https://github.com/wapenshaw/nuprint/commit/7e660aafc63d61485822b4e142b1ff5163637cc0))
* **tauri:** serve preview images on a blocking thread ([3c9a33f](https://github.com/wapenshaw/nuprint/commit/3c9a33f7a63765174f787ac2f0055390f3b8bc26))


### Refactoring

* adopt cfg_select!, if-let guards and newer std helpers ([e268929](https://github.com/wapenshaw/nuprint/commit/e2689295b2c1b8c24bedccdf3246677393f83eca))
* **core:** move app info and diagnostics export into their own module ([2a16e66](https://github.com/wapenshaw/nuprint/commit/2a16e66fc1b1ed32a958a2dd390f0be86a0c18af))
* **core:** move discovery and printer management into its own module ([db8403f](https://github.com/wapenshaw/nuprint/commit/db8403faad1eb84fcdd27445348587935bd01c46))
* **core:** move job admission and queue controls into their own module ([1878bfd](https://github.com/wapenshaw/nuprint/commit/1878bfd7f2e002c55e796635ac0e2db3a84ba3ad))
* **core:** move logging and its tests into their own module ([b96b2a2](https://github.com/wapenshaw/nuprint/commit/b96b2a2446795b6b23a71fb4e686d972e8c38b8e))
* **core:** move preview and source handling into its own module ([e026dd5](https://github.com/wapenshaw/nuprint/commit/e026dd5ad317d66467f4aca99b36acba838b96e8))
* **core:** move shutdown and failure handling into their own module ([307942a](https://github.com/wapenshaw/nuprint/commit/307942ad586ace45896c0c86548d8b4375bfe67e))
* **core:** move the dispatcher and hardware claim into their own module ([aa0a935](https://github.com/wapenshaw/nuprint/commit/aa0a9352af1b814af6d96620790f17a7ccaf8c40))
* drop clones of values that are not used again ([074a4e9](https://github.com/wapenshaw/nuprint/commit/074a4e95b54cc6bfb45c1869e04c1a8854079c55))
* move the front ends to apps/tauri and apps/slint ([981b3b7](https://github.com/wapenshaw/nuprint/commit/981b3b729dc25a2a43ede272d815c21e4b952035))
* **slint:** move preview scheduling into a preview module ([79b0d1c](https://github.com/wapenshaw/nuprint/commit/79b0d1ca797d4f0e83d3a0ad2504160e55f76648))
* **slint:** move service event handling into its own module ([9fcfdb7](https://github.com/wapenshaw/nuprint/commit/9fcfdb75ccd13f27c496d4e38dbd5802de50b7ae))
* **slint:** move startup into a bootstrap module ([a5c3a90](https://github.com/wapenshaw/nuprint/commit/a5c3a90ddf745ef40200b8f9d5f02659e7ad9871))
* **slint:** move the context and its reloads into ctx.rs ([7ec3efa](https://github.com/wapenshaw/nuprint/commit/7ec3efa0a8679a01456b4c6d707302c68ba051cc))
* **slint:** move the sync functions into a sync module ([7e57d93](https://github.com/wapenshaw/nuprint/commit/7e57d938a26a89a97620ffd4f0bb11d018317374))
* **slint:** move the UI state structs into a state module ([c2dae2d](https://github.com/wapenshaw/nuprint/commit/c2dae2d3ac5180a950ae58e061f7eb48b0c157a8))
* **slint:** move view conversion into a view module ([3c4f277](https://github.com/wapenshaw/nuprint/commit/3c4f27714e0d5aa679d9da413162ace9bae70f27))
* **slint:** narrow visibility left over from the split ([3d47ff7](https://github.com/wapenshaw/nuprint/commit/3d47ff790aafc5f992102bd8f2ae2efd15ba78bb))
* **slint:** split the screen callbacks into feature modules ([a2b7525](https://github.com/wapenshaw/nuprint/commit/a2b75257d21615510be691eb3dc9ae186a91f754))

## 1.0.0 (2026-10-29)

First public release.

* Print notes, pictures and single PDF pages to the ZEITEL SC03h over Bluetooth LE from the Tauri desktop app (Windows, macOS, Linux) or the `nuprint` CLI, with an exact bitmap preview and a durable job queue.
* 34 experimental profiles for models whose vendor-app settings match the SC03h.

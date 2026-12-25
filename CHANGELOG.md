## [0.129.0](https://github.com/koharu-rs/koharu/compare/0.128.0..0.129.0) - 2026-12-25

### ⛰️  Features

- *(llm)* Switch uncensored Muse Glimmer 1.5 30B to HauhauCS's build - ([4bbb6bf](https://github.com/koharu-rs/koharu/commit/4bbb6bfd301d9530254b50d688126bf9126f574f))

### 🐛 Bug Fixes

- *(llm)* Drop the oldest turns in a window too small for a summary, which held none of the conversation - ([d18e8db](https://github.com/koharu-rs/koharu/commit/d18e8dbe6d49e7155724a6b21daad625231276de))

### ⚙️ Miscellaneous Tasks

- Remove Baberu OCR and manga-ocr-ar-experimental - ([7e5dff3](https://github.com/koharu-rs/koharu/commit/7e5dff356f83a34f2cefa3a71dcf6877dec5d827))
- Update sponsors [skip ci] - ([f624822](https://github.com/koharu-rs/koharu/commit/f624822e24b6200c04c2b78ad994f9d91dee8735))

## [0.128.0](https://github.com/koharu-rs/koharu/compare/0.127.3..0.128.0) - 2026-12-23

### ⛰️  Features

- *(desktop)* Add a desktop pet that acts out what Koharu is doing - ([81281e9](https://github.com/koharu-rs/koharu/commit/81281e9b4f4be43f2357f1a50e78132dad19d4ae))

## [0.127.3](https://github.com/koharu-rs/koharu/compare/0.127.2..0.127.3) - 2026-12-21

### 🐛 Bug Fixes

- *(diffusion)* Load stable-diffusion.cpp master-1278, built with ROCm 10.2 - ([218cd78](https://github.com/koharu-rs/koharu/commit/218cd789c63f02d68eca427ccb4c8d34c4141584))
- *(llama)* Load llama.cpp b13569, built with ROCm 10.2 - ([ed64131](https://github.com/koharu-rs/koharu/commit/ed64131cac4ce65a2c3be787c174868319d461f1))
- *(torch)* Load LibTorch 2.16 with ROCm 10.2 - ([be233c8](https://github.com/koharu-rs/koharu/commit/be233c8cd31afb573fd2e709136ca3981e9590ce))

## [0.127.2](https://github.com/koharu-rs/koharu/compare/0.127.1..0.127.2) - 2026-12-20

### 🐛 Bug Fixes

- *(diffusion)* Load stable-diffusion.cpp master-1275 - ([6526dba](https://github.com/koharu-rs/koharu/commit/6526dba20299e54a265ac530590beda0d4cdf4a1))
- *(llama)* Load llama.cpp b13548, which Windows can open on AMD GPUs - ([c941b12](https://github.com/koharu-rs/koharu/commit/c941b12b17515132dff259be2ec1d932d9ef9764))

## [0.127.1](https://github.com/koharu-rs/koharu/compare/0.127.0..0.127.1) - 2026-12-20

### 🐛 Bug Fixes

- *(diffusion)* Load stable-diffusion.cpp master-1266 - ([443b350](https://github.com/koharu-rs/koharu/commit/443b350e76f882497c0eca9403e4f651194599aa))
- *(hardware)* Run on NVIDIA drivers from CUDA 13.0 - ([5354d30](https://github.com/koharu-rs/koharu/commit/5354d30938175519fa672ca789f8e40f18caa057))
- *(llama)* Load llama.cpp b13526 - ([c10ee67](https://github.com/koharu-rs/koharu/commit/c10ee679665b26e1760e2e5c5e0aa016600cdabf))
- *(reader)* Show an imported long strip one page at a time ([#2118](https://github.com/koharu-rs/koharu/issues/2118)) - ([a4cb47a](https://github.com/koharu-rs/koharu/commit/a4cb47a584ce6994031ccb6abd1f214915e92df9))

## [0.127.0](https://github.com/koharu-rs/koharu/compare/0.126.1..0.127.0) - 2026-12-20

### ⛰️  Features

- *(editor)* Act on every selected page or layer from the right-click menu - ([c2fdec0](https://github.com/koharu-rs/koharu/commit/c2fdec09f9a92d853c979e2d8910f9b32ebbff20))
- *(editor)* Hold Show Original shortcut to compare ([#1981](https://github.com/koharu-rs/koharu/issues/1981)) - ([dfc0984](https://github.com/koharu-rs/koharu/commit/dfc09842242e54411bdee54ec8cf33994fa0c2f5))

### 🐛 Bug Fixes

- *(desktop)* Keep G-SYNC off for Koharu with a profile in NVIDIA's driver, against flicker on OLED displays - ([9a3870d](https://github.com/koharu-rs/koharu/commit/9a3870ddfcd4bbf954fec2f36bb5f685481026b1))

### 🚜 Refactor

- *(runtime)* Call HIP, the CUDA driver, OpenCL, and glibc through -sys crates - ([d282230](https://github.com/koharu-rs/koharu/commit/d28223026a178ac5547d74903952be18bbc7ba02))

### 🎨 Styling

- *(desktop)* Order the window's imports as rustfmt does - ([c142aa4](https://github.com/koharu-rs/koharu/commit/c142aa4f547cc5d394f48c0e05476d20e5fff9bc))

### ⚙️ Miscellaneous Tasks

- Run Cargo through cargo-gc - ([fb2c17d](https://github.com/koharu-rs/koharu/commit/fb2c17d400cba06b868c0a8dea0d2760d8c09fc1))

## [0.126.1](https://github.com/koharu-rs/koharu/compare/0.126.0..0.126.1) - 2026-12-19

### 🐛 Bug Fixes

- *(llm)* Remove Index-Nailong, Qingqiu-MT, Ternary Bonsai, and LFM3 from the catalog - ([4ec0340](https://github.com/koharu-rs/koharu/commit/4ec034064cf8a32294d4ccc05d9bdf59e6713659))

### 📚 Documentation

- Drop the notes on Sakura's language and licence - ([23f4b99](https://github.com/koharu-rs/koharu/commit/23f4b9948a0181cd06661afafc5591bc402b86aa))

## [0.126.0](https://github.com/koharu-rs/koharu/compare/0.125.0..0.126.0) - 2026-12-19

### ⛰️  Features

- *(llm)* Add Index-Nailong 9B, Sakura 14B, Qingqiu-MT 9B, Ternary Bonsai 2.5 27B, and Inkling 2 Mini - ([98aa38c](https://github.com/koharu-rs/koharu/commit/98aa38cf535b64dd89acc21d6dbc3ffb0db417a6))
- *(llm)* Add Muse Glimmer 1.5 30B and its uncensored build - ([29d78c9](https://github.com/koharu-rs/koharu/commit/29d78c9b2df9a1dfa13dde7fd83c37c48ad57b93))

### 🐛 Bug Fixes

- *(llama)* Free a draft context before its target, so unloading a model that drafts no longer aborts - ([beb3d4f](https://github.com/koharu-rs/koharu/commit/beb3d4f7dc465431402c6f98cae210a736fde839))
- *(llama)* Load llama.cpp b13494 - ([380e635](https://github.com/koharu-rs/koharu/commit/380e6355c767b4e1d8f3fc85ae21ee16ae16c55b))

### 🚜 Refactor

- *(llm)* Split reading a local model's reply from its markup's format, and simplify the Gemma 4 call reader - ([ebf8f75](https://github.com/koharu-rs/koharu/commit/ebf8f757a0c219786caa8fcc38b3515892a55a7a))

## [0.125.0](https://github.com/koharu-rs/koharu/compare/0.124.0..0.125.0) - 2026-12-19

### ⛰️  Features

- *(editor)* List what Find finds with each replacement previewed, and show saved styles with samples (#2076, #773, #593) - ([311e7c0](https://github.com/koharu-rs/koharu/commit/311e7c035c33535c1413f3487206015c9f55d9a6))
- *(editor)* Save a text's style in the browser and apply it to others ([#593](https://github.com/koharu-rs/koharu/issues/593)) - ([59fca15](https://github.com/koharu-rs/koharu/commit/59fca157dcff6302fd6488bd61703acadb43af3e))
- *(editor)* Change a text's size, leading, tracking, and border width by dragging or the wheel, shown live ([#2087](https://github.com/koharu-rs/koharu/issues/2087)) - ([5c993b1](https://github.com/koharu-rs/koharu/commit/5c993b1981e8721e7a7a85ad40bde3094f65f316))
- *(editor)* Replace found texts, one or all in one undo step ([#773](https://github.com/koharu-rs/koharu/issues/773)) - ([727c761](https://github.com/koharu-rs/koharu/commit/727c76196939c9933d80c692ffe9d48684be1677))
- *(editor)* Find texts across pages with Ctrl+F ([#2076](https://github.com/koharu-rs/koharu/issues/2076)) - ([90d2023](https://github.com/koharu-rs/koharu/commit/90d2023eb5bf3e020485b6d8835742ad88c61cfc))
- *(editor)* Pin the type bar where it's dragged ([#2088](https://github.com/koharu-rs/koharu/issues/2088)) - ([1a997b0](https://github.com/koharu-rs/koharu/commit/1a997b01daf1ac2850b512e25a5105e6a9aacfd3))
- *(llm)* Translate with a Google Antigravity sign-in through its CLI, downloaded when missing ([#2103](https://github.com/koharu-rs/koharu/issues/2103)) - ([9c82ce9](https://github.com/koharu-rs/koharu/commit/9c82ce9fd51f602f6aad956eda00b163fe2ede70))

### 🐛 Bug Fixes

- *(agent)* Describe a ref briefly in the edit tool's schema, so the tools fit their budget again - ([980757e](https://github.com/koharu-rs/koharu/commit/980757e8da546e1757a9ec36b363ff82ca337271))
- *(editor)* Repair the layer under the stroke when none is selected, so Remove no longer covers the texts ([#2102](https://github.com/koharu-rs/koharu/issues/2102)) - ([f44a162](https://github.com/koharu-rs/koharu/commit/f44a162dc22246c1b340eefc6fd64b48600f38b4))
- *(runtime)* Count a download's bytes as they arrive, and end a cancelled one - ([610c709](https://github.com/koharu-rs/koharu/commit/610c7095bae41998152f4fdf00a0f89e341a902f))

### 🚜 Refactor

- *(editor)* Split the type bar's number field and previews out, and drag a number by the pointer's place - ([8e2e3ff](https://github.com/koharu-rs/koharu/commit/8e2e3ff32058b151739053f0902f327676bacc4a))

### 📚 Documentation

- Describe finding and replacing text, dragged type values, the pinned type bar, and saved styles - ([55a733c](https://github.com/koharu-rs/koharu/commit/55a733cba1220848440469516258c2174955efb8))

## [0.124.0](https://github.com/koharu-rs/koharu/compare/0.123.1..0.124.0) - 2026-12-19

### ⛰️  Features

- *(ocr)* Switch PaddleOCR-VL to its manga fine-tune - ([33df1ec](https://github.com/koharu-rs/koharu/commit/33df1ecaa04dbb6ee18a0f0ffd7ee66148508f36))
- *(ocr)* Add PaddleOCR-VL 1.8 as a recognizer - ([bae7849](https://github.com/koharu-rs/koharu/commit/bae78498743b4f920d327ba120457ef108f255cc))

### 🚜 Refactor

- *(ocr)* Tidy the recognize stage and chat template - ([620f99b](https://github.com/koharu-rs/koharu/commit/620f99bba705483f0dc635fd1342f9d83339488d))
- Simplify negated conditions and name flag arguments - ([fc75a12](https://github.com/koharu-rs/koharu/commit/fc75a12cccb28fd1f7837f613cf1539144f63507))

## [0.123.1](https://github.com/koharu-rs/koharu/compare/0.123.0..0.123.1) - 2026-12-17

### 🐛 Bug Fixes

- *(canvas)* Make the drawn box the text block again, without running detection in it (reverts 8234d3a4 and be2aa3b3) - ([6e7ed43](https://github.com/koharu-rs/koharu/commit/6e7ed43ab5bccae93780a34dd159eb1c5f497695))
- *(desktop)* Show the window once the interface is drawn on it, so it no longer opens black, and keep one starting screen until the open project is read - ([de38f89](https://github.com/koharu-rs/koharu/commit/de38f893436365deb36bce61c729b79d489fb49e))

## [0.123.0](https://github.com/koharu-rs/koharu/compare/0.122.5..0.123.0) - 2026-12-15

### ⛰️  Features

- *(llm)* Add Qwen 4 35B A3B Uncensored - ([b95750b](https://github.com/koharu-rs/koharu/commit/b95750b2e685cd13c0203f934f5bd65789c9526d))

### 📚 Documentation

- List the uncensored local models by size - ([97865d0](https://github.com/koharu-rs/koharu/commit/97865d034916e892ef8a84e8f754f0c2204b6def))

## [0.122.5](https://github.com/koharu-rs/koharu/compare/0.122.4..0.122.5) - 2026-12-15

### 🐛 Bug Fixes

- *(translate)* Ask a page again when its answer leaves a text blank - ([efbb184](https://github.com/koharu-rs/koharu/commit/efbb1842614f659b739e295cec1e0bb175faec31))

## [0.122.4](https://github.com/koharu-rs/koharu/compare/0.122.3..0.122.4) - 2026-12-15

### 🐛 Bug Fixes

- *(desktop)* Keep input off the closing browser when CEF's frames fall back to software, so the window no longer ignores every click and key ([#2047](https://github.com/koharu-rs/koharu/issues/2047)) - ([9ee491e](https://github.com/koharu-rs/koharu/commit/9ee491e3ee5c8ce3d0cbdacb80967653144eb027))
- *(inpaint)* Draw FLUX.3 Klein's windows at a megapixel at most, as the other edit models do ([#2046](https://github.com/koharu-rs/koharu/issues/2046)) - ([c161b78](https://github.com/koharu-rs/koharu/commit/c161b78e67648963f7908ab821b9e0214e27a17b))
- *(llm)* Drop the repeat penalty from the general local models, so translation no longer leaves texts blank - ([ee924be](https://github.com/koharu-rs/koharu/commit/ee924be60d47ef36aeeec1db58ff577baf713569))

## [0.122.3](https://github.com/koharu-rs/koharu/compare/0.122.2..0.122.3) - 2026-12-14

### 🐛 Bug Fixes

- *(canvas)* Run only detection in a text block box and add the box where it finds none - ([be2aa3b](https://github.com/koharu-rs/koharu/commit/be2aa3b3ebbc3bd69b266129cb467d19e27ee95d))

## [0.122.2](https://github.com/koharu-rs/koharu/compare/0.122.1..0.122.2) - 2026-12-14

### 🐛 Bug Fixes

- *(canvas)* Run detection and the other stages in a text block box - ([8234d3a](https://github.com/koharu-rs/koharu/commit/8234d3a43a87036ae78ef02043ec4d68537cad8f))

## [0.122.1](https://github.com/koharu-rs/koharu/compare/0.122.0..0.122.1) - 2026-12-14

### ⚡ Performance

- *(gallery)* Download pages concurrently and reopen existing projects as-is - ([efebacd](https://github.com/koharu-rs/koharu/commit/efebacdd2a19ef152e63729329e9f261d170e639))

## [0.122.0](https://github.com/koharu-rs/koharu/compare/0.121.6..0.122.0) - 2026-12-14

### ⛰️  Features

- *(export)* Write JPEG XL pages - ([ef4599e](https://github.com/koharu-rs/koharu/commit/ef4599e3177125432831bc16674fd6f5326fe2b9))
- *(export)* Write AVIF pages - ([5996894](https://github.com/koharu-rs/koharu/commit/5996894eddb0842035538abbf699b07634d25598))
- *(import)* Open AVIF and JPEG XL pages - ([391480d](https://github.com/koharu-rs/koharu/commit/391480d5049726c7991cbac3b3e59875c2593332))

### 📚 Documentation

- Fold OCR into the detection feature - ([b3663a1](https://github.com/koharu-rs/koharu/commit/b3663a1f33b129f9c8483df0fa6c652c474f0e92))
- Fold pens and ICC into the canvas and projects features - ([71c9158](https://github.com/koharu-rs/koharu/commit/71c91586e47de98d44e5418adba347450bf6586b))
- List pen support and ICC color management - ([e3d1d4d](https://github.com/koharu-rs/koharu/commit/e3d1d4d8a3b38127667c8e170766683749f4c665))
- List AVIF and JPEG XL, the gallery and the reader, and the CMake and NASM builds need - ([dca6e79](https://github.com/koharu-rs/koharu/commit/dca6e797293243bae550ef998f40fff926bbe254))

## [0.121.6](https://github.com/koharu-rs/koharu/compare/0.121.5..0.121.6) - 2026-12-14

### 🐛 Bug Fixes

- *(pipeline)* Write the translation history's answers in the one-line layout the local grammar allows - ([847ffa1](https://github.com/koharu-rs/koharu/commit/847ffa14b566c167722e2b6f93f277fc0972fcf6))

### 🚜 Refactor

- *(pipeline)* Move the translation history's answer writer from koharu-llm into the translate stage - ([25f2d13](https://github.com/koharu-rs/koharu/commit/25f2d135e33e143401ce05fa6069b71e610928b8))

## [0.121.5](https://github.com/koharu-rs/koharu/compare/0.121.4..0.121.5) - 2026-12-13

### 🐛 Bug Fixes

- *(diffusion)* Load stable-diffusion.cpp master-1236 - ([2f2a0bd](https://github.com/koharu-rs/koharu/commit/2f2a0bd2c6d15e1dfcf6e74ce6d66e333c532db1))
- *(llama)* Load llama.cpp b13171 - ([9be3e86](https://github.com/koharu-rs/koharu/commit/9be3e86612aa4a8b408a8bd0351df3adc4c5c443))

### 🚜 Refactor

- *(llama)* Sync koharu-llama with llama-cpp-rs at 7c1275b - ([ac42391](https://github.com/koharu-rs/koharu/commit/ac42391c764308c53a546a5d2e5832668f5078c9))

## [0.121.4](https://github.com/koharu-rs/koharu/compare/0.121.3..0.121.4) - 2026-12-13

### 🐛 Bug Fixes

- *(desktop)* Declare Bluetooth, camera, microphone and location use on macOS, so a passkey step in the Kindle sign-in no longer gets the app killed - ([944e8bb](https://github.com/koharu-rs/koharu/commit/944e8bb35052d675127f983a609195efb40d1030))

## [0.121.3](https://github.com/koharu-rs/koharu/compare/0.121.2..0.121.3) - 2026-12-12

### 🐛 Bug Fixes

- *(translate)* Open every text's key with a 0, so LM Studio no longer moves 10 and up ahead of 01 to 09 and puts translations on the wrong texts ([#2019](https://github.com/koharu-rs/koharu/issues/2019)) - ([fab2656](https://github.com/koharu-rs/koharu/commit/fab26566b445a5551ac36c21ba6063f90c996680))

## [0.121.2](https://github.com/koharu-rs/koharu/compare/0.121.1..0.121.2) - 2026-12-12

### 🐛 Bug Fixes

- *(canvas)* Give the select tool back when an edit a double click started ends, so leaving text no longer needs a trip to the toolbar - ([2e5a467](https://github.com/koharu-rs/koharu/commit/2e5a46708a16e8d04537c48822f7c074af8bbfc9))

### ⚙️ Miscellaneous Tasks

- Reuse the main build's cached dependencies for macOS releases - ([9003ecc](https://github.com/koharu-rs/koharu/commit/9003ecc7db644641a0216497f892d44bf8f2e1ba))

## [0.121.1](https://github.com/koharu-rs/koharu/compare/0.121.0..0.121.1) - 2026-12-12

### 🐛 Bug Fixes

- *(desktop)* Send input method text only to a focused field, so a Pinyin \ after a canvas click no longer types 、 into the blurred field - ([d418296](https://github.com/koharu-rs/koharu/commit/d418296a02986215ec7b37e30f89072c05e2bea2))
- *(inpaint)* Match an edit's tone only away from the mask, so a fill no longer puts back the coloured lettering and glow it erased - ([e969de7](https://github.com/koharu-rs/koharu/commit/e969de76bab12e115e8a69fce7ddba0cdbdd5bff))
- *(inpaint)* Edit Ideogram 4.6 windows at most a megapixel, as Qwen-Image does, and run its denoiser in INT8 - ([e66283b](https://github.com/koharu-rs/koharu/commit/e66283bcb76de0ad0e2826465a0cea82e3bf73eb))
- *(llm)* Load the local agent's projector so it sees pages, and keep the 1 GiB margin free past the MTP drafter - ([ec1c4e0](https://github.com/koharu-rs/koharu/commit/ec1c4e02ecce889c601e0b5add29f03356d384b1))

### ⚙️ Miscellaneous Tasks

- Mark a release latest only after every platform has uploaded - ([ced93ca](https://github.com/koharu-rs/koharu/commit/ced93cade4d6a066fc99a362e488a92bae0767ad))

## [0.121.0](https://github.com/koharu-rs/koharu/compare/0.120.0..0.121.0) - 2026-12-12

### ⛰️  Features

- *(inpaint)* Bring back Qwen-Image 2.1 Turbo and add Qwen-Image 2.1 Uncensored as its own inpainter - ([5dd373c](https://github.com/koharu-rs/koharu/commit/5dd373c1a6cf2bab8720f5b8e411b6661545b28b))

## [0.120.0](https://github.com/koharu-rs/koharu/compare/0.119.1..0.120.0) - 2026-12-12

### ⛰️  Features

- *(diffusion)* Run Qwen-Image 2.1 Turbo on ChatR Labs' Uncensored Omni weights with their 4-step Turbo LoRA - ([49266ea](https://github.com/koharu-rs/koharu/commit/49266eae0778fbabb79e4458746f1cc3fcd04192))
- *(inpaint)* Name Qwen-Image 2.1 Uncensored in the interface and docs - ([619ce14](https://github.com/koharu-rs/koharu/commit/619ce1435294627997e0bebe712900bced2dbe30))

### 🐛 Bug Fixes

- *(llm)* Update rig to 0.48.0-rc.1, so a page a provider blocks is skipped instead of ending the translation - ([78d354a](https://github.com/koharu-rs/koharu/commit/78d354aec8701b0abd230185e9ccd2be0e5d5e95))

## [0.119.1](https://github.com/koharu-rs/koharu/compare/0.119.0..0.119.1) - 2026-12-11

### 🐛 Bug Fixes

- *(llm)* Ask ChatGPT for the models Codex 0.177.1 offers, so GPT-6.3 Astra is listed - ([a251313](https://github.com/koharu-rs/koharu/commit/a251313f76f548656d23d162e3295f363387b1ed))

### 📚 Documentation

- *(readme)* Drop the model license notices - ([d910fc3](https://github.com/koharu-rs/koharu/commit/d910fc30a8bc764d1026702974df4452482b1863))

## [0.119.0](https://github.com/koharu-rs/koharu/compare/0.118.0..0.119.0) - 2026-12-11

### ⛰️  Features

- *(hardware)* Show the GPU in use and GPUs that can't run models in Settings and the page rail - ([be7f275](https://github.com/koharu-rs/koharu/commit/be7f27557b59cc0a42ec7d51db822252806af635))

## [0.118.0](https://github.com/koharu-rs/koharu/compare/0.117.4..0.118.0) - 2026-12-11

### ⛰️  Features

- *(inpaint)* Add Ideogram 4.6 dev for clean-up and Generative Fill - ([511aa3c](https://github.com/koharu-rs/koharu/commit/511aa3c1300b20fc5811a52c747dd2f36879f462))
- *(layers)* Show masks beside their layer and list a block's clean-up as a raster layer - ([386ee92](https://github.com/koharu-rs/koharu/commit/386ee929a9732937c740eaadcf7e7963e83f483c))

### 🐛 Bug Fixes

- *(pipeline)* Letter the run example in the app's default fonts, and add --target - ([fab6d90](https://github.com/koharu-rs/koharu/commit/fab6d902b5c3c6643aaf5ee0621ea3a4fe966962))

### 🚜 Refactor

- *(scene)* Move table upgrades into a migrations folder - ([6fa1349](https://github.com/koharu-rs/koharu/commit/6fa13491f1cbaaede3dbe61bb044751421c7d3ed))

## [0.117.4](https://github.com/koharu-rs/koharu/compare/0.117.3..0.117.4) - 2026-12-10

### 🐛 Bug Fixes

- *(macos)* Require macOS 26, the runtime libraries' minimum - ([5efdc97](https://github.com/koharu-rs/koharu/commit/5efdc97954d98390b79fa366d2fab907180181a3))

## [0.117.3](https://github.com/koharu-rs/koharu/compare/0.117.2..0.117.3) - 2026-12-09

### 🐛 Bug Fixes

- *(llm)* Pin Qwen 4 35B A3B to a revision that still exists on the Hub - ([6744cd9](https://github.com/koharu-rs/koharu/commit/6744cd97379969061bdf4441a290e13fcc6396f4))

## [0.117.2](https://github.com/koharu-rs/koharu/compare/0.117.1..0.117.2) - 2026-12-09

### 🐛 Bug Fixes

- *(diffusion)* Load stable-diffusion.cpp master-1206, which tries an allocation its memory precheck doubts instead of refusing it - ([434ed30](https://github.com/koharu-rs/koharu/commit/434ed3062a619b818267f2d2f927d720db424c76))

### ⚡ Performance

- *(desktop)* Redraw the canvas only for a change that names a page it shows, not every change in a run ([#1957](https://github.com/koharu-rs/koharu/issues/1957)) - ([bce26d1](https://github.com/koharu-rs/koharu/commit/bce26d1d1cc61a614850caac57be8d78e9dff03c))

### ⚙️ Miscellaneous Tasks

- Update sponsors ([#1959](https://github.com/koharu-rs/koharu/issues/1959)) - ([8a0a88c](https://github.com/koharu-rs/koharu/commit/8a0a88c2be3161a23cc3a78d27221af085d1be71))

## [0.117.1](https://github.com/koharu-rs/koharu/compare/0.117.0..0.117.1) - 2026-12-08

### 🐛 Bug Fixes

- *(canvas)* A gesture ends only when its own mouse button is let go, other buttons pressed during it change nothing ([#1923](https://github.com/koharu-rs/koharu/issues/1923)) - ([9b15570](https://github.com/koharu-rs/koharu/commit/9b1557045099f9e9868c24a682f8d612ab513004))
- *(desktop)* Reset the interface's page zoom as it loads, so a zoom Chromium kept no longer shrinks the canvas inside its area ([#1939](https://github.com/koharu-rs/koharu/issues/1939)) - ([8459c6d](https://github.com/koharu-rs/koharu/commit/8459c6dd6b23d42ecc7d6ead68d09e0e364d27e9))
- *(desktop)* Build the tauri fork's right-click menu filter on Linux and macOS - ([d872b9a](https://github.com/koharu-rs/koharu/commit/d872b9aa4b1e546126032633f371bb297328c6fc))
- *(desktop)* Drop Back, Forward, Print and View page source from the interface's right-click menu - ([7ca6938](https://github.com/koharu-rs/koharu/commit/7ca69382b6e55282cf3a9ec26c60da357f60d0ba))
- *(export)* Name exported images and PSDs after their pages' files, asking first when the folder holds files of that kind ([#1593](https://github.com/koharu-rs/koharu/issues/1593)) - ([a6eb973](https://github.com/koharu-rs/koharu/commit/a6eb97348ee57255c7d6446e1d4858ed5af38faa))
- *(inpaint)* Redo a clean-up moved on its own under its mask, and clear its old tiles where they are - ([5f05cd2](https://github.com/koharu-rs/koharu/commit/5f05cd27101c7fbe68a7df3fe45728186b11144e))
- *(psd)* Take craft-psd's main, which flags folders' pixels irrelevant as Photoshop does, and write TySh with its writer - ([99c6868](https://github.com/koharu-rs/koharu/commit/99c68684345e893bfd5623f73e944b07d9f24c9f))
- *(ui)* Select All Layers selects the layers inside panels, balloons, and groups too, as Photoshop's does ([#1949](https://github.com/koharu-rs/koharu/issues/1949)) - ([689dd78](https://github.com/koharu-rs/koharu/commit/689dd784126813d9cc8beda63348ce01508fb3fb))
- *(ui)* Drop the right-click guard, now that the runtime strips the browser's menu entries - ([4932db9](https://github.com/koharu-rs/koharu/commit/4932db913865e02d7a3649132b4212bfedf83a44))

### 🚜 Refactor

- *(psd)* Write type layers' EngineData with craft-psd's writer - ([f484a9e](https://github.com/koharu-rs/koharu/commit/f484a9e3991dde62ec6f44944d449cd8b6561d32))

### ⚡ Performance

- *(llm)* Decode a local model's CPU layers on a thread per physical core, up to 8, not llama.cpp's 4 ([#1948](https://github.com/koharu-rs/koharu/issues/1948)) - ([8a85cac](https://github.com/koharu-rs/koharu/commit/8a85cac5ee6a911409c63fb000cdf6a469219564))
- *(pipeline)* Blank neighbours' glyphs in an OCR crop in one pass over the masks, with histogram medians ([#1945](https://github.com/koharu-rs/koharu/issues/1945)) - ([c720fe0](https://github.com/koharu-rs/koharu/commit/c720fe06cc1e40598a4a8d394c48b06fb15793a6))
- *(psd)* Write PSDs with craft-psd, which packs channels on rayon ([#1942](https://github.com/koharu-rs/koharu/issues/1942)) - ([a7a99ab](https://github.com/koharu-rs/koharu/commit/a7a99abef9563e50b0d7e1dcb319c2fc77190b53))
- *(scene)* Skip reading and inflating the old bytes of tiles a pixel write replaces whole ([#1946](https://github.com/koharu-rs/koharu/issues/1946)) - ([1e51857](https://github.com/koharu-rs/koharu/commit/1e5185734c401f0c3ac2dcb34236bc5705211438))
- Flood each balloon once a page, decode each page once, and bound large balloons' raster ([#1929](https://github.com/koharu-rs/koharu/issues/1929)) - ([dcfc2de](https://github.com/koharu-rs/koharu/commit/dcfc2de8dc0699b3a6cd2f57ce4577aff3dc92ad))
- Save a JPEG page with no transparency without drawing it over white first ([#1941](https://github.com/koharu-rs/koharu/issues/1941)) - ([b4733e5](https://github.com/koharu-rs/koharu/commit/b4733e54550a311f3f1c7f67e5d1ec5cd25e12f3))
- Encode exported pages in parallel while the next is drawn, as PDF import renders its pages ([#1940](https://github.com/koharu-rs/koharu/issues/1940)) - ([909b5eb](https://github.com/koharu-rs/koharu/commit/909b5ebcc00dedbf92266e25c71bff6f206ec217))

## New Contributors ❤️

* @Kagura-Nanaa made their first contribution in [#1593](https://github.com/koharu-rs/koharu/pull/1593)

## [0.117.0](https://github.com/koharu-rs/koharu/compare/0.116.3..0.117.0) - 2026-12-05

### ⛰️  Features

- *(llm)* Add PLaMo 3 Translate 0.8B, 2B, 8B, and 31B as translation models - ([cd75d77](https://github.com/koharu-rs/koharu/commit/cd75d7732d4628c3e83a40767ec3737d023e33a5))

### 🚜 Refactor

- Tidy PLaMo 3 Translate's target language plumbing - ([403e219](https://github.com/koharu-rs/koharu/commit/403e219f7eccc7baa07aac1162c0bede933fab52))

## [0.116.3](https://github.com/koharu-rs/koharu/compare/0.116.2..0.116.3) - 2026-12-05

### 🐛 Bug Fixes

- *(desktop)* Commit text being typed before an export, and when a project closes, another opens, or Koharu quits ([#1905](https://github.com/koharu-rs/koharu/issues/1905)) - ([769ed4c](https://github.com/koharu-rs/koharu/commit/769ed4c3cc5214367f24d4c5f8d8058cc35cafe3))
- *(llm)* Hold a local request to its tokens, not its positions, so a page image near the context is too long instead of failing in decode ([#1919](https://github.com/koharu-rs/koharu/issues/1919)) - ([f90d502](https://github.com/koharu-rs/koharu/commit/f90d50273d9ab36168bc14b8af385e0686424695))
- *(pipeline)* Wait for a model load to leave the runtime as it shuts down, since a load already polling still panicked on exit mid-download (RUST-R8) ([#1906](https://github.com/koharu-rs/koharu/issues/1906)) - ([d0d19f8](https://github.com/koharu-rs/koharu/commit/d0d19f80b8bd0171f608a0a9f886fc44b7dc5711))
- *(renderer)* Leave a PNG colour emoji blank and draw the rest of the page, which one such emoji stopped from drawing or exporting ([#1918](https://github.com/koharu-rs/koharu/issues/1918)) - ([2d69656](https://github.com/koharu-rs/koharu/commit/2d6965655c1e1a4348c5b4acd097d2c101967c5d))
- Let a lost GPU's canvas texture go and fail a surface configured on a lost GPU, instead of panicking in wgpu on either ([#1916](https://github.com/koharu-rs/koharu/issues/1916)) - ([d72346c](https://github.com/koharu-rs/koharu/commit/d72346c24cee082fb531697f27f64879edd3e357))
- Reopen Koharu through Explorer when it starts elevated on Windows, where Chromium ended it to relaunch without elevation ([#1913](https://github.com/koharu-rs/koharu/issues/1913)) - ([392cc51](https://github.com/koharu-rs/koharu/commit/392cc516dc58235507f72b7b0787c594908755d1))
- Story no longer jumps while scrolling up past pages it hasn't measured ([#1907](https://github.com/koharu-rs/koharu/issues/1907)) - ([3a5f2f1](https://github.com/koharu-rs/koharu/commit/3a5f2f1830a210f759e1bf292ae9777ceeda7564))
- Show and hide locked layers as Photoshop does, and offer only the layer controls their locks allow ([#1910](https://github.com/koharu-rs/koharu/issues/1910)) - ([672e001](https://github.com/koharu-rs/koharu/commit/672e00155eb5886b9475b909cf607ed5537e042d))

### ⚡ Performance

- *(ui)* Reread only the Story pages a change names ([#1914](https://github.com/koharu-rs/koharu/issues/1914)) - ([220f497](https://github.com/koharu-rs/koharu/commit/220f497b7435d892eac090f485d597a20d53a244))

## New Contributors ❤️

* @Kippus0s made their first contribution in [#1914](https://github.com/koharu-rs/koharu/pull/1914)

## [0.116.2](https://github.com/koharu-rs/koharu/compare/0.116.1..0.116.2) - 2026-12-05

### 🐛 Bug Fixes

- *(renderer)* Keep a vertical word of capitals upright when a colour or other style covers only some of its letters - ([4eb5b9b](https://github.com/koharu-rs/koharu/commit/4eb5b9bd94236bb5a27dd2a4ebe84564a5f1d816))

### 🧪 Testing

- *(renderer)* Set the sideways layout and drawing tests' capitals sideways, as the default now stands them upright - ([cac91b1](https://github.com/koharu-rs/koharu/commit/cac91b1ecf8e7edbce03c81667454a06b850024d))

## [0.116.1](https://github.com/koharu-rs/koharu/compare/0.116.0..0.116.1) - 2026-12-05

### 🐛 Bug Fixes

- *(renderer)* Stand a single Latin letter or a word of capitals and digits upright in vertical text - ([50b6c14](https://github.com/koharu-rs/koharu/commit/50b6c145d646517f3e454a5b9d97dea5e445c2aa))

## [0.116.0](https://github.com/koharu-rs/koharu/compare/0.115.0..0.116.0) - 2026-12-05

### ⛰️  Features

- *(canvas)* A box text being typed shows its frame's handles, which resize the box, as Photoshop's paragraph type box does - ([2af1cdb](https://github.com/koharu-rs/koharu/commit/2af1cdb7fe39a143a5e8b4c5968e15d60c2b35cd))
- *(canvas)* An Alt-drag with select copies the selected layers where it goes, as Photoshop's Move tool does - ([f7502f4](https://github.com/koharu-rs/koharu/commit/f7502f45faac06bc6b0bc3782c7644746400374d))
- *(canvas)* Shift keeps a move along an axis or a diagonal - ([ecab145](https://github.com/koharu-rs/koharu/commit/ecab1454901bb6542a6bd7eaff4e2e0609609adf))
- *(canvas)* Undo and redo what's typed while typing, a run of typing or deleting at once - ([9fcb0c9](https://github.com/koharu-rs/koharu/commit/9fcb0c97926ecf9fba04611edc634443e69bf016))
- *(canvas)* Select a line at three clicks and a paragraph at four while typing, and start a new text over one with a Shift-click, as Photoshop does - ([4ea4440](https://github.com/koharu-rs/koharu/commit/4ea4440edf354b79e6884595fcc50bd7e02c1add))
- *(canvas)* Move the text being typed from just outside it or with Ctrl, and pick the type tool at a double click with select, as Photoshop does - ([fd7f5ec](https://github.com/koharu-rs/koharu/commit/fd7f5ec1ad2154f6ff67f3daf3b84d43106236ae))
- *(ui)* A leading field in the type bar, and Alt+↑ and Alt+↓ to step it, as in Photoshop - ([e9530e4](https://github.com/koharu-rs/koharu/commit/e9530e4fcd3131c761a821f65dfe2998cb5b9360))
- *(ui)* [ and ] make the brush a step smaller and larger, as in Photoshop - ([7eae1c1](https://github.com/koharu-rs/koharu/commit/7eae1c18fccc1688733b77e6419b183e3e449d18))
- *(ui)* Photoshop's type keys, Ctrl+Shift+> and < for the font size and Ctrl+Shift+L, C, and R to align - ([52ec0b9](https://github.com/koharu-rs/koharu/commit/52ec0b9a2bdccbfb88852ef74273b9cc523887f7))
- Rotate View, R, turns the view as the pointer goes round it, Shift in 15° steps, Esc or a double click on it to set it upright, as Photoshop's does - ([9cc8807](https://github.com/koharu-rs/koharu/commit/9cc880712865e11509761e8b8bd40526f92847ba))
- Tab types a tab while typing, which goes on to the next tab stop, every 4 ems - ([eef03db](https://github.com/koharu-rs/koharu/commit/eef03dbc9698cd6ff713cdcb6e2a8ecaddb1749f))
- Tracking, a character value in thousandths of an em, set in the type bar or with Alt+← and Alt+→ and written to PSD, in project format 1.6.0 - ([0076fec](https://github.com/koharu-rs/koharu/commit/0076fec63a784815602d82e85dbd9aba88824ab8))

### 🐛 Bug Fixes

- *(bundle)* Install the license files at the top of the install folder rather than under _up_/_up_ - ([29bdcfc](https://github.com/koharu-rs/koharu/commit/29bdcfcda7ca22f8610ba65556a056a699581769))
- *(canvas)* A press away from typed text only commits it, as Photoshop's click to commit does ([#1899](https://github.com/koharu-rs/koharu/issues/1899)) - ([ece7960](https://github.com/koharu-rs/koharu/commit/ece79600295425f789b2aa56d7fd636db1d32ef2))
- *(desktop)* Zoom the canvas with a macOS trackpad pinch, which the desktop dropped before the canvas ([#1902](https://github.com/koharu-rs/koharu/issues/1902)) - ([b71daed](https://github.com/koharu-rs/koharu/commit/b71daed1fa4b752fd2c2a5908ac64abd7e958979))
- *(desktop)* Match file extensions in any case in the Linux import and export dialogs ([#1901](https://github.com/koharu-rs/koharu/issues/1901)) - ([b42dd7a](https://github.com/koharu-rs/koharu/commit/b42dd7ad157d6e25820cd344751eab856dfda966))
- *(ui)* Record one lettering change on several texts as one undo step, a typed size's fit included, and leave locked texts alone ([#1904](https://github.com/koharu-rs/koharu/issues/1904)) - ([73a55ef](https://github.com/koharu-rs/koharu/commit/73a55ef2afe8ba75ef57b347127a250aecd86bb1))
- *(ui)* The type bar keeps off a typed box's handles, shows Auto leading and size as the values they draw at, an unset alignment as start, and tracking under leading - ([5e71333](https://github.com/koharu-rs/koharu/commit/5e713337f91376eaab8375bdbd12fc11be651bec))
- Typing's Ctrl+A, C, X, V, Z, and Y and the editor's letter shortcuts take their US key on layouts without Latin letters, such as Russian ([#1900](https://github.com/koharu-rs/koharu/issues/1900)) - ([c8f8f64](https://github.com/koharu-rs/koharu/commit/c8f8f642c1ef721e269a570637ed411429d09671))

### 🚜 Refactor

- One drag state for the text being typed, and shared helpers for Shift's turn step, tab stops, clamping, and the type bar's key steps - ([d8edd03](https://github.com/koharu-rs/koharu/commit/d8edd0323d801db73544e638375375856e177a40))

### ⚙️ Miscellaneous Tasks

- *(desktop)* Debug_pointer holds Shift too, for checks of Shift's drags on the canvas - ([09bd4dc](https://github.com/koharu-rs/koharu/commit/09bd4dcf931d56a41a46cfa5f1366d1a331e6c65))

## New Contributors ❤️

* @vivanpoddar made their first contribution in [#1901](https://github.com/koharu-rs/koharu/pull/1901)

## [0.115.0](https://github.com/koharu-rs/koharu/compare/0.114.0..0.115.0) - 2026-12-04

### ⛰️  Features

- *(agent)* Let the agent and MCP clients unload models, as Edit → Unload Models does ([#1590](https://github.com/koharu-rs/koharu/issues/1590)) - ([90fda9f](https://github.com/koharu-rs/koharu/commit/90fda9fafc51ff50c47eae40d84cd34f091c7656))
- *(agent)* Let the agent and MCP clients import files and export pages, and rename view_page to view ([#1631](https://github.com/koharu-rs/koharu/issues/1631)) - ([48c2c7e](https://github.com/koharu-rs/koharu/commit/48c2c7ecb2190b2367071a80f85459e813d11ede))

### 🐛 Bug Fixes

- *(canvas)* Type the characters Option makes on macOS, as the Alt menu rule passed them on and they were lost ([#1789](https://github.com/koharu-rs/koharu/issues/1789)) - ([1921bb5](https://github.com/koharu-rs/koharu/commit/1921bb513d65b5e8c7eb91aee7aa65b1cc5f47d0))
- *(config)* Read and write secrets on a blocking thread, one at a time, as a keyring waiting to be unlocked held up the async workers ([#1788](https://github.com/koharu-rs/koharu/issues/1788)) - ([2d22ab8](https://github.com/koharu-rs/koharu/commit/2d22ab8be7e3b85d897297cac72bdfc786e68492))
- *(desktop)* Skip the ._ files a Mac leaves beside pages when importing files and folders, as archives already do, where one failed the whole import ([#1887](https://github.com/koharu-rs/koharu/issues/1887)) - ([bd35416](https://github.com/koharu-rs/koharu/commit/bd354166991d1c31b26c732085e2d6b03773929d))
- *(desktop)* Keep one clipboard handle for canvas copy and paste, as X11 lost copied text when each copy dropped its own ([#1719](https://github.com/koharu-rs/koharu/issues/1719)) - ([79ef844](https://github.com/koharu-rs/koharu/commit/79ef844e837003a777f90231eef08484f9bfe97b))
- *(pages)* Shrink a very wide page's thumbnail to WebP's width limit, as encoding past it panicked ([#1717](https://github.com/koharu-rs/koharu/issues/1717)) - ([71c289e](https://github.com/koharu-rs/koharu/commit/71c289e1e3f1050aae82b909fdaa762087a6e868))
- *(pipeline)* Don't panic telling a scheduler the runtime already shut down as Koharu quits ([#1721](https://github.com/koharu-rs/koharu/issues/1721)) - ([cf77a6b](https://github.com/koharu-rs/koharu/commit/cf77a6b7aba20b9fc5b0e538416154ad720a9d78))
- *(renderer)* Decode an image as large as the renderer draws, as image's 512 MiB default refused pages it accepts ([#1886](https://github.com/koharu-rs/koharu/issues/1886)) - ([09151c3](https://github.com/koharu-rs/koharu/commit/09151c3c069e4e1b61f097c723f17910bccbd5c2))
- *(renderer)* Place a hyphen on its last letter's first byte, as one after a letter of two bytes panicked in vertical and justified text ([#1790](https://github.com/koharu-rs/koharu/issues/1790)) - ([40f3ef1](https://github.com/koharu-rs/koharu/commit/40f3ef1b1b945a0fadbecf3c792275cafd9dd584))
- *(runtime)* Keep a removed version's lock file, as a process waiting on it and the next to open the path could both hold the lock ([#1720](https://github.com/koharu-rs/koharu/issues/1720)) - ([f446f36](https://github.com/koharu-rs/koharu/commit/f446f361ff388cafcb7b289879819982f6c224a8))
- *(sentry)* Send an interface envelope that doesn't parse straight to the transport, as the client's client report made it print to stderr and panic ([#1718](https://github.com/koharu-rs/koharu/issues/1718)) - ([e54c1d7](https://github.com/koharu-rs/koharu/commit/e54c1d75a0420e7a6410a30046e10a38019eebcc))
- *(ui)* Disable Edit's Undo, Redo, Paste, Select All Layers and Delete, and the View menu, while Settings or the reader shows, as their shortcuts are, where they acted on a page nobody could see ([#1888](https://github.com/koharu-rs/koharu/issues/1888)) - ([7c90600](https://github.com/koharu-rs/koharu/commit/7c90600f118e2c7c070022b55ad7eb9257543204))
- *(ui)* Leave Space to a button, check box or switch the keyboard focused, in the editor and the reader ([#1759](https://github.com/koharu-rs/koharu/issues/1759)) - ([f71a2b2](https://github.com/koharu-rs/koharu/commit/f71a2b2e117e0d0089a65ebb319e116cfd21bfee))
- *(ui)* Let go of selected pages an undo or an agent took away, so a run on selected pages and the selected counts see only pages there are ([#1723](https://github.com/koharu-rs/koharu/issues/1723)) - ([353f1dc](https://github.com/koharu-rs/koharu/commit/353f1dcc1bc38a1af3bd674f451ab8174319c9f2))
- *(ui)* Close and retry the update dialog after a Windows install that couldn't start its installer, which already let go of the update ([#1722](https://github.com/koharu-rs/koharu/issues/1722)) - ([48a52a6](https://github.com/koharu-rs/koharu/commit/48a52a690b33a15b91026dd267da7e463a8ff817))
- *(ui)* Keep Story's focused page by its id, so removing pages doesn't crash the list ([#1802](https://github.com/koharu-rs/koharu/issues/1802)) - ([439fd5e](https://github.com/koharu-rs/koharu/commit/439fd5eb6acb779ebec4e0ae45a054f24454f618))

### ⚡ Performance

- Draw thumbnails and exports without filling the renderer's cache - ([18b519d](https://github.com/koharu-rs/koharu/commit/18b519d854e8865802edb2eeb493cdf75e1b6fa8))

## New Contributors ❤️

* @ibrahimmaq14 made their first contribution in [#1590](https://github.com/koharu-rs/koharu/pull/1590)
* @PBandDev made their first contribution in [#1631](https://github.com/koharu-rs/koharu/pull/1631)
* @Mittalnew made their first contribution in [#1802](https://github.com/koharu-rs/koharu/pull/1802)

## [0.114.0](https://github.com/koharu-rs/koharu/compare/0.113.2..0.114.0) - 2026-12-04

### ⛰️  Features

- List OpenCode and the other vendors rig connects, and sign in to GitHub Copilot ([#1884](https://github.com/koharu-rs/koharu/issues/1884)) - ([42f43ab](https://github.com/koharu-rs/koharu/commit/42f43abda978d04c660db2607f40cccfdde94b33))

### 🐛 Bug Fixes

- Wrap and copy errors in the activity popover, which now collapses to its title, and give error toasts its size and layout - ([a8677ba](https://github.com/koharu-rs/koharu/commit/a8677ba9ee537ba7c6918660be0354b452c2b500))

## [0.113.2](https://github.com/koharu-rs/koharu/compare/0.113.1..0.113.2) - 2026-12-04

### 🐛 Bug Fixes

- Give back libtorch's cached memory on Macs too, which kept every run's peak held after it ended - ([ef05a53](https://github.com/koharu-rs/koharu/commit/ef05a5379ee3600e0bd6e1116bb773dbe3608dbc))

## [0.113.1](https://github.com/koharu-rs/koharu/compare/0.113.0..0.113.1) - 2026-12-04

### 🐛 Bug Fixes

- Leave a background's region out of the agent's tool schemas, which it pushed past the 32,000 characters they may take - ([d9e6286](https://github.com/koharu-rs/koharu/commit/d9e628661d60813e1d681d1f11a22c928574aea9))

## [0.113.0](https://github.com/koharu-rs/koharu/compare/0.112.0..0.113.0) - 2026-12-04

### ⛰️  Features

- Keep an imported long strip as one file whose pages show regions of it, and export them as that strip again ([#1867](https://github.com/koharu-rs/koharu/issues/1867)) - ([9e31899](https://github.com/koharu-rs/koharu/commit/9e31899419451fd3ca6f23b5b1b4fecb26d30b9e))

### 🐛 Bug Fixes

- Name the app Koharu in Windows menus and installers, keeping the MSI upgrade code - ([ae75091](https://github.com/koharu-rs/koharu/commit/ae75091270ceb266ba04d94088fa90c2c74d0bc3))

### 📚 Documentation

- Double-quote the rendering page's description, whose apostrophe broke its front matter and the Mintlify deployment - ([bda4530](https://github.com/koharu-rs/koharu/commit/bda45309eb30b3e442f1be7a8e30ee6034f81302))
- List the arrow-key nudge and Ctrl+V, JPEG and WebP export everywhere, and the type bar in the quickstart - ([4361bc0](https://github.com/koharu-rs/koharu/commit/4361bc06b361351a1ad84aa3666beb6a34d93692))
- Describe skewing, distorting, and perspective on the canvas ([#1865](https://github.com/koharu-rs/koharu/issues/1865)) - ([26e2eb4](https://github.com/koharu-rs/koharu/commit/26e2eb458a140e26fa34293587e039b3300e768f))
- Say a pen's pressure sets the brush width and its eraser end erases ([#1864](https://github.com/koharu-rs/koharu/issues/1864)) - ([e5ca373](https://github.com/koharu-rs/koharu/commit/e5ca373f092da9c209419ca57afac35452e4fa00))

## New Contributors ❤️

* @mintlify[bot] made their first contribution in [#1865](https://github.com/koharu-rs/koharu/pull/1865)

## [0.112.0](https://github.com/koharu-rs/koharu/compare/0.111.0..0.112.0) - 2026-12-04

### ⛰️  Features

- *(llm)* Add Qwen 4 35B A3B - ([8f2d5cb](https://github.com/koharu-rs/koharu/commit/8f2d5cbdf379ae547ea6238524d3594294dc60f4))

### 🐛 Bug Fixes

- *(llama)* Load llama.cpp b12973 - ([d84762c](https://github.com/koharu-rs/koharu/commit/d84762ccb8c232512b8acca2d755060da3fbf16a))

## [0.111.0](https://github.com/koharu-rs/koharu/compare/0.110.0..0.111.0) - 2026-12-04

### ⛰️  Features

- Mark an area by colour with the Magic Wand (W), and paint a clean spot of the page over a smear with the Clone Stamp (S) (#1727, #1726) - ([45049da](https://github.com/koharu-rs/koharu/commit/45049dac45c08237e921aa6bab5fc7c7c5dfcd66))

### 📚 Documentation

- Describe the Magic Wand and the Clone Stamp, and their keys (#1727, #1726) - ([65a905d](https://github.com/koharu-rs/koharu/commit/65a905d9815da237ec5632002f626ff954e83454))
- List the rulers, grid, and snapping keys, and the Canvas settings (#979, #940) - ([e6c0f73](https://github.com/koharu-rs/koharu/commit/e6c0f73d8f90284df4ff98739052b896d707a569))

## [0.110.0](https://github.com/koharu-rs/koharu/compare/0.109.0..0.110.0) - 2026-12-04

### ⛰️  Features

- Change any command's or tool's key in Settings → Keyboard, which asks before taking a key another has and resets to Photoshop's, and show the keys as set in the menus and tooltips ([#1737](https://github.com/koharu-rs/koharu/issues/1737)) - ([d57f93c](https://github.com/koharu-rs/koharu/commit/d57f93cad33a5d3e96b122871a36ba0c30a05003))
- Zoom in, zoom out, and show the page at 100% on Photoshop's keys, Ctrl+=, Ctrl+-, and Ctrl+1, also in the View menu ([#1767](https://github.com/koharu-rs/koharu/issues/1767)) - ([a74acb7](https://github.com/koharu-rs/koharu/commit/a74acb7d5d0e89c0080908ceef676265cea4de39))
- Open a double-clicked .khr where it is, and import an image, CBZ, CBR, or PDF opened with Koharu, also while it runs ([#1775](https://github.com/koharu-rs/koharu/issues/1775)) - ([e863014](https://github.com/koharu-rs/koharu/commit/e8630149c018f0bbe8076d2c2dfb4512f0b30669))
- Keep the computer awake while a run or a download goes on ([#1752](https://github.com/koharu-rs/koharu/issues/1752)) - ([311e17a](https://github.com/koharu-rs/koharu/commit/311e17acb7e52548c01af5eeed50f9b269ca0981))
- Draw as wide as a pen presses, erase with its eraser end whatever the tool, and end a pen's stroke on the button its press held ([#147](https://github.com/koharu-rs/koharu/issues/147)) - ([5881c8c](https://github.com/koharu-rs/koharu/commit/5881c8c0cbf0e0170fd90d4babf6cacc3bfe6858))

### 🐛 Bug Fixes

- Name a key's holder once in Settings → Keyboard's Japanese and Korean move prompt ([#1737](https://github.com/koharu-rs/koharu/issues/1737)) - ([3677efb](https://github.com/koharu-rs/koharu/commit/3677efbe4f74456335038a3be13cd4a0202b333a))
- Convert an imported page from its embedded colour profile to sRGB, so an Adobe RGB or print grey page comes in as a browser shows it ([#1783](https://github.com/koharu-rs/koharu/issues/1783)) - ([4c333eb](https://github.com/koharu-rs/koharu/commit/4c333eb7702997e52d89be409dd05c54a0de6155))
- Import a scanned PDF's pages at the scan's own size ([#1776](https://github.com/koharu-rs/koharu/issues/1776)) - ([9c0f18a](https://github.com/koharu-rs/koharu/commit/9c0f18a9b8f28a82c3bd0ba57f9aefbb7937b723))

### 📚 Documentation

- Say how to give a tool or command another key in Settings → Keyboard ([#1737](https://github.com/koharu-rs/koharu/issues/1737)) - ([f0df99b](https://github.com/koharu-rs/koharu/commit/f0df99bb45f024bf9ec0b2d1aad51c8604ef9cb8))
- List the zoom keys, Ctrl+=, Ctrl+-, and Ctrl+1 ([#1767](https://github.com/koharu-rs/koharu/issues/1767)) - ([cfbd43b](https://github.com/koharu-rs/koharu/commit/cfbd43b3cb267860dc2dd20dcef510c05d1a0e49))
- Keep the computer awake while a run or a download goes on - ([a122ca2](https://github.com/koharu-rs/koharu/commit/a122ca22167fbe6b6f01f3fa1cac701f88b74e65))
- Say a scanned PDF's page comes in at the scan's own size ([#1776](https://github.com/koharu-rs/koharu/issues/1776)) - ([a10861f](https://github.com/koharu-rs/koharu/commit/a10861f2c18d73d16a4a7e95db9327484f868506))
- Explain how an imported page's colour profile becomes sRGB ([#1783](https://github.com/koharu-rs/koharu/issues/1783)) - ([b1adf6c](https://github.com/koharu-rs/koharu/commit/b1adf6c61b079aac5d058ab3790c9215bb7127dc))

## [0.109.0](https://github.com/koharu-rs/koharu/compare/0.108.0..0.109.0) - 2026-12-04

### ⛰️  Features

- Pick the color around the page in Settings → Canvas, as Photoshop's canvas color, so a dark or a light page's edges show ([#940](https://github.com/koharu-rs/koharu/issues/940)) - ([b0d8e4b](https://github.com/koharu-rs/koharu/commit/b0d8e4b35f495fb8944a62897089c8eb46ea256e))
- Show rulers and a grid on the canvas, snap moves, resizes, and new boxes to the grid, and turn in 15° steps with Shift ([#979](https://github.com/koharu-rs/koharu/issues/979)) - ([104bac6](https://github.com/koharu-rs/koharu/commit/104bac69a00238b03b53f1d30eb4992fbf1a4a8f))

### 🐛 Bug Fixes

- Translate each page after the project's earlier pages as they are now, so a corrected name carries on and reopening the project loses nothing - ([0949be2](https://github.com/koharu-rs/koharu/commit/0949be2c0ee8cf174979ffdca08e81747670c2f0))

## [0.108.0](https://github.com/koharu-rs/koharu/compare/0.107.1..0.108.0) - 2026-12-04

### ⛰️  Features

- Distort a text by Ctrl-dragging a corner, or put it in perspective with Ctrl+Alt+Shift, still editable, in project format 1.4.0 ([#433](https://github.com/koharu-rs/koharu/issues/433)) - ([1c4d689](https://github.com/koharu-rs/koharu/commit/1c4d689a516a5782e4cb4727ffb7dad61b99d449))
- Skew a layer by Ctrl-dragging a side, as Photoshop's Free Transform does (part of #433) - ([e233c71](https://github.com/koharu-rs/koharu/commit/e233c71199a02303841b7b2f00df2b8a349d743c))

### 🐛 Bug Fixes

- Keep a perspective drag on the side it started along, stop a distort before a side collapses, and outline a steep frame through its corners ([#433](https://github.com/koharu-rs/koharu/issues/433)) - ([8986abb](https://github.com/koharu-rs/koharu/commit/8986abb7273e43b81496a3426d85eba7770f2417))
- Take an OpenAI-compatible server's context window from its model list when none is set - ([7a07880](https://github.com/koharu-rs/koharu/commit/7a07880ec89d83ba5052d7404046b94ba8007739))

## [0.107.1](https://github.com/koharu-rs/koharu/compare/0.107.0..0.107.1) - 2026-12-03

### 🐛 Bug Fixes

- Switch between reading and editing, open, and close a project without black flashes, a squeezed or late spread, or a stale zoom - ([48d3a45](https://github.com/koharu-rs/koharu/commit/48d3a452901ae03a5c3e56079c9dc1be3100a5cb))

## [0.107.0](https://github.com/koharu-rs/koharu/compare/0.106.3..0.107.0) - 2026-12-03

### ⛰️  Features

- Add pages by dropping files and folders on the window or pasting an image, and keep the editor's shortcuts working after a menu closes - ([dd544a5](https://github.com/koharu-rs/koharu/commit/dd544a5e026db2c29c5b9a4550f631b6bc6515a2))
- Cut webtoon strips into pages at their gutters, for vertical gallery chapters and long imported images - ([83164b6](https://github.com/koharu-rs/koharu/commit/83164b6d8f02143dbd49261a49a33020efbd841c))

## [0.106.3](https://github.com/koharu-rs/koharu/compare/0.106.2..0.106.3) - 2026-12-03

### 🐛 Bug Fixes

- *(diffusion)* Load stable-diffusion.cpp master-1175, which moves text-encoder weights to RAM instead of rereading them - ([8ec75de](https://github.com/koharu-rs/koharu/commit/8ec75deb55f4e465b00ca85ae119d7f10cc27cb8))
- *(feedback)* Attach the window, canvas included, and keep typed keys from the editor's shortcuts - ([ae2bb9c](https://github.com/koharu-rs/koharu/commit/ae2bb9c0d3a35352107c91dadf8775e900991725))
- *(llama)* Load llama.cpp b12939 - ([e9cec9c](https://github.com/koharu-rs/koharu/commit/e9cec9c96438b6f0ad7625da435716b71d0f828d))

### 📚 Documentation

- Link each LLM family's Hugging Face collection instead of every model in the README - ([0335d65](https://github.com/koharu-rs/koharu/commit/0335d65fd9f2456f14b45f6498b27484242b3e94))

## [0.106.2](https://github.com/koharu-rs/koharu/compare/0.106.1..0.106.2) - 2026-12-03

### 🐛 Bug Fixes

- Show long model names whole in the model list and the translator setting - ([cdf601e](https://github.com/koharu-rs/koharu/commit/cdf601e8d9d767e453820788e214f205608c5a37))

## [0.106.1](https://github.com/koharu-rs/koharu/compare/0.106.0..0.106.1) - 2026-12-03

### 🐛 Bug Fixes

- Stop the launch crash on older Intel GPUs on Windows, on a wgpu pin with the fix for gfx-rs/wgpu#9845 - ([b0214ae](https://github.com/koharu-rs/koharu/commit/b0214ae86ea221c670ba5ffa15870d89df72494f))

### ⚙️ Miscellaneous Tasks

- Retry a failed release build or asset upload once - ([2216d21](https://github.com/koharu-rs/koharu/commit/2216d21c44d780cf29befd33e6a67a14cf9f00b1))

## [0.106.0](https://github.com/koharu-rs/koharu/compare/0.105.2..0.106.0) - 2026-12-02

### ⛰️  Features

- *(llm)* Add Hy-MT3 1.8B, 7B, and 30B A3B as translation models - ([97d2132](https://github.com/koharu-rs/koharu/commit/97d213274f93ead6add770070a5808cf19a1896a))

## [0.105.2](https://github.com/koharu-rs/koharu/compare/0.105.1..0.105.2) - 2026-12-02

### 🐛 Bug Fixes

- *(inpaint)* Match a removal's tone under the mask and the drawing's colour, carrying local corrections across lettering - ([dae94eb](https://github.com/koharu-rs/koharu/commit/dae94eb90842ab3e5f25252d9550cd4262a8d939))
- *(inpaint)* Match a redraw's levels on luminance and its local tone past screentone, so grey pages stay grey - ([780364e](https://github.com/koharu-rs/koharu/commit/780364e51b90dca94aa548fbe9fe5cb55e5eb0f0))
- *(pipeline)* Make onomatopoeia and style detection opt-in, with mask dilation and the lettering thresholds under Advanced - ([6403f34](https://github.com/koharu-rs/koharu/commit/6403f34665b6371b9a96e4183e446efd573917ad))

## [0.105.1](https://github.com/koharu-rs/koharu/compare/0.105.0..0.105.1) - 2026-12-02

### 🐛 Bug Fixes

- *(inpaint)* Align edit models' drawings to their window and match its levels with tone curves ([#1651](https://github.com/koharu-rs/koharu/issues/1651)) - ([8671154](https://github.com/koharu-rs/koharu/commit/8671154ae0a0467c4d5d95c10eaa0296844e7650))

## New Contributors ❤️

* @lanseningfeng made their first contribution in [#1651](https://github.com/koharu-rs/koharu/pull/1651)

## [0.105.0](https://github.com/koharu-rs/koharu/compare/0.104.0..0.105.0) - 2026-12-02

### ⛰️  Features

- *(ui)* Copy an error toast's message - ([cec7c76](https://github.com/koharu-rs/koharu/commit/cec7c7662b60ae4d2128143965c748bc0d1a1449))

### 🐛 Bug Fixes

- *(diffusion)* Load stable-diffusion.cpp master-1171 - ([b64a7e4](https://github.com/koharu-rs/koharu/commit/b64a7e45a8f1ab814c2e3b5641d7a2555b4fcbc6))
- *(diffusion)* Show what stable-diffusion.cpp logged when a generation fails - ([a885677](https://github.com/koharu-rs/koharu/commit/a88567761ab9ee253c864bab8698f2a170dc3943))
- *(llama)* Load llama.cpp b12914 - ([e37b6fc](https://github.com/koharu-rs/koharu/commit/e37b6fc2c40478501a97c78257a4bb6d4b3c7253))
- *(ui)* Wrap long tooltip labels and show tooltips only while their trigger is hovered ([#1649](https://github.com/koharu-rs/koharu/issues/1649)) - ([25d7376](https://github.com/koharu-rs/koharu/commit/25d73765b966548598d23a582a34eb61cdcbbc49))
- *(ui)* Wrap long unbroken words in toast messages - ([abe71ea](https://github.com/koharu-rs/koharu/commit/abe71eaba803f6a48b00ec6d0388f65918fa9c97))

### 🚜 Refactor

- *(diffusion)* Set sd.cpp's options by chained setters and generate on a shared model - ([ec32728](https://github.com/koharu-rs/koharu/commit/ec327281ef7aea3db4d9f12e038fe602835a1b50))

### ⚡ Performance

- *(diffusion)* Run FLUX.3 Klein's and Qwen-Image's denoisers in INT8 - ([b3256e1](https://github.com/koharu-rs/koharu/commit/b3256e16a1352a5c50e77c7920c93e756e5cfa60))
- *(llm)* Draft local replies with a model's multi-token-prediction layers - ([801bdfe](https://github.com/koharu-rs/koharu/commit/801bdfeda28d67932417807098fac57ac800ca15))

### ⚙️ Miscellaneous Tasks

- *(llm)* Let the prompt example set the sampling temperature - ([32a8cfb](https://github.com/koharu-rs/koharu/commit/32a8cfb973a00fa84c2eb32919bca3a22c86db8d))
- *(llm)* Add a CLI example that prompts a model - ([ed4335d](https://github.com/koharu-rs/koharu/commit/ed4335dbd31e2ebf2a8414afa23343440d347fc7))

## New Contributors ❤️

* @aneek0 made their first contribution in [#1649](https://github.com/koharu-rs/koharu/pull/1649)

## [0.104.0](https://github.com/koharu-rs/koharu/compare/0.103.1..0.104.0) - 2026-12-02

### ⛰️  Features

- *(ui)* Show download speed, amount done and time left under the progress bar ([#1645](https://github.com/koharu-rs/koharu/issues/1645)) - ([c7d6fb8](https://github.com/koharu-rs/koharu/commit/c7d6fb85e38ab52e0a5438062db3a210756a7efc))

### 🐛 Bug Fixes

- *(llm)* Give the agent's local model its whole trained context, as far as free memory holds - ([8f83e96](https://github.com/koharu-rs/koharu/commit/8f83e96e6d359d8a7b4d430d1b35ba09463a9999))

## [0.103.1](https://github.com/koharu-rs/koharu/compare/0.103.0..0.103.1) - 2026-12-01

### 🐛 Bug Fixes

- *(build)* Install the tauri CLI whose AppImage AppRun is 0755, which appimagetool now requires - ([57dc415](https://github.com/koharu-rs/koharu/commit/57dc415c5b61a19682dc1533bd74c31a6ff214bb))

## [0.103.0](https://github.com/koharu-rs/koharu/compare/0.102.2..0.103.0) - 2026-12-01

### ⛰️  Features

- *(i18n)* Add Vietnamese UI translation ([#1599](https://github.com/koharu-rs/koharu/issues/1599)) - ([a2781ed](https://github.com/koharu-rs/koharu/commit/a2781edeedd693298078d2cd61277a1ae4190e0e))

### 🐛 Bug Fixes

- *(ui)* Show hover styles where Chromium reports no hover-capable pointer - ([9380f7b](https://github.com/koharu-rs/koharu/commit/9380f7b3327879b36b3a35db2bcf34d507af5428))

## [0.102.2](https://github.com/koharu-rs/koharu/compare/0.102.1..0.102.2) - 2026-11-27

### 🐛 Bug Fixes

- *(pipeline)* Give LaMa a mask over art as it is, without the border that hid the art between glyphs and washed out its fills - ([8aeccf5](https://github.com/koharu-rs/koharu/commit/8aeccf509d4c7b66833ee5ff7ee4e3915fd99744))

## [0.102.1](https://github.com/koharu-rs/koharu/compare/0.102.0..0.102.1) - 2026-11-27

### 🐛 Bug Fixes

- *(renderer)* Keep Vietnamese words on one line where they fit ([#1586](https://github.com/koharu-rs/koharu/issues/1586)) - ([fdd0406](https://github.com/koharu-rs/koharu/commit/fdd040658ae25460fb599c0a48c9e29c1fa31a24))

## New Contributors ❤️

* @surinatheworld made their first contribution in [#1586](https://github.com/koharu-rs/koharu/pull/1586)

## [0.102.0](https://github.com/koharu-rs/koharu/compare/0.101.2..0.102.0) - 2026-11-27

### ⛰️  Features

- *(export)* JPEG and WebP at the quality the export asks for, CBZs of either, and PNGs in only the channels a page needs ([#932](https://github.com/koharu-rs/koharu/issues/932)) - ([62d4de9](https://github.com/koharu-rs/koharu/commit/62d4de9f3edfaedf478e9b509d0f960a65eaef2c))

### 🐛 Bug Fixes

- *(ui)* Don't check for updates at launch in a dev build - ([6f6ced3](https://github.com/koharu-rs/koharu/commit/6f6ced3c9290d50f4d8adfe0b17aac34bc9b1ef5))

### ⚙️ Miscellaneous Tasks

- Keep only line tables in debug builds, whose full debug information made every link rewrite a 1.3 GB PDB - ([16ee751](https://github.com/koharu-rs/koharu/commit/16ee751922278ea962b04023df9d664bb5d94176))

## [0.101.2](https://github.com/koharu-rs/koharu/compare/0.101.1..0.101.2) - 2026-11-27

### 🐛 Bug Fixes

- *(renderer)* Centre sideways text in a column on its font's em box, and a bracket turned among upright characters on its ink ([#1576](https://github.com/koharu-rs/koharu/issues/1576)) - ([b18a8d9](https://github.com/koharu-rs/koharu/commit/b18a8d99f306c8a86544b5ea6aab8f1949f9894d))

## [0.101.1](https://github.com/koharu-rs/koharu/compare/0.101.0..0.101.1) - 2026-11-27

### 🐛 Bug Fixes

- *(ml)* Grow a text's box over the glyphs it cuts, whose rest clean-up left when the box ended inside a line ([#1572](https://github.com/koharu-rs/koharu/issues/1572)) - ([e1d22ae](https://github.com/koharu-rs/koharu/commit/e1d22aed238b9e5b89db3b8ae5d3a78081ae8128))

## [0.101.0](https://github.com/koharu-rs/koharu/compare/0.100.3..0.101.0) - 2026-11-27

### ⛰️  Features

- Stand selected characters of a column upright, sideways, or in one cell, and set emphasis marks beside them, in project format 1.3.0 - ([962de5b](https://github.com/koharu-rs/koharu/commit/962de5b731a3e2c4c1a3c04ae6e461fd0ea1e4fb))

## [0.100.3](https://github.com/koharu-rs/koharu/compare/0.100.2..0.100.3) - 2026-11-26

### 🐛 Bug Fixes

- *(updater)* Install Windows updates in passive mode, whose msiexec can ask for the admin rights an MSI install needs - ([f26a0cf](https://github.com/koharu-rs/koharu/commit/f26a0cf4e2f134be74b3ce063a1de19b6c5e31d0))
- Take Show Original on the key a layout gives US \'s virtual key, º on a Spanish keyboard, which the View menu now names, and Fit on the 0 key wherever a layout puts it - ([c3137bc](https://github.com/koharu-rs/koharu/commit/c3137bcec0592899080ad4d798f283c5080a47ce))

### 🧪 Testing

- Expect a balloon text's room past its split and a margin narrowed at the page's size, and set a fuller sentence in the ellipse that shrinks it - ([8affd38](https://github.com/koharu-rs/koharu/commit/8affd38aa5386f129b9440728a0bee5af3ee8252))

## [0.100.2](https://github.com/koharu-rs/koharu/compare/0.100.1..0.100.2) - 2026-11-26

### 🐛 Bug Fixes

- Centre vertical text in its balloon share, which reaches past the lines splitting a balloon, size a page by its balloon texts, set a balloon's like texts at one size, keep margins to three quarters, never letter in grey, and set ellipses, middle dots and AAT fonts' brackets right in vertical text - ([83cd4d9](https://github.com/koharu-rs/koharu/commit/83cd4d9659ee1f0cc90067b1cbe8fe324a383437))

## [0.100.1](https://github.com/koharu-rs/koharu/compare/0.100.0..0.100.1) - 2026-11-26

### 🐛 Bug Fixes

- *(ui)* Keep what's typed in the Pipeline settings' text boxes, so an input method's composition no longer leaves each step behind - ([f2249e4](https://github.com/koharu-rs/koharu/commit/f2249e480714dc2fa799e390857992c6cd35c144))

### 🧪 Testing

- *(renderer)* Set a kernel style's test text in an installed sans-serif, which CI's Linux runner has in place of Arial - ([8dc3b93](https://github.com/koharu-rs/koharu/commit/8dc3b93f47b227e8af9ac9573b21a48f9d6ce844))

## [0.100.0](https://github.com/koharu-rs/koharu/compare/0.99.0..0.100.0) - 2026-11-26

### ⛰️  Features

- Letter each translation in its source's kernel style, with styles the project keeps and Settings seeds, steadier font readings, and Chinese lines breaking around quotation marks - ([7955303](https://github.com/koharu-rs/koharu/commit/7955303e336fa0e3b71545d8a86b5333bd0bd73a))

### 🐛 Bug Fixes

- *(ml)* Keep upright lettering upright by re-averaging its tilt over the edges near it, and read a block of short columns wider than tall as vertical - ([3745d87](https://github.com/koharu-rs/koharu/commit/3745d87029652fadf6c024491ded6918837dd84c))
- *(pipeline)* Grow a text its balloon would leave empty toward its source's size, break drawn-out sounds in their runs, overflow past a balloon's top and foot rather than its sides, outline every text, and cap outlines at an eighth of its size - ([c784a40](https://github.com/koharu-rs/koharu/commit/c784a404213b5218155e2a1d9b7b91dc7ebdc369))
- *(pipeline)* Keep small text at its page's size, hyphenated from nine tenths of it and past its balloon where no hyphen lifts it, and shrink sound effects, free text, and overflow off other texts' letters - ([e101154](https://github.com/koharu-rs/koharu/commit/e1011543a0d639a377e5c4cf559fc6efd0cfb91f))
- *(ui)* Take react-colorful 5.8.2 from npm in place of the fork pin - ([4016358](https://github.com/koharu-rs/koharu/commit/401635800669d865c0851746b40ac58b0b7b1ff1))
- Type accents and input-method text on Linux, on a winit-gtk4 pin that gives its GTK 4 backend an input method - ([ede5017](https://github.com/koharu-rs/koharu/commit/ede501747112297edcac8fedd5d193ff9bef6516))

### 📚 Documentation

- Show the current editor in the README's screenshot, its window cut out with rounded, transparent corners - ([95532f8](https://github.com/koharu-rs/koharu/commit/95532f83aae7e153306b60d327f9fad4bdde6896))
- Fold the top tabs into one flat sidebar of sections, with Reference last, as Mintlify's own docs have no tabs - ([f6d4935](https://github.com/koharu-rs/koharu/commit/f6d493546bb5f45116cc2af281fb28da4628f1ce))
- Show the homepage's illustrations on the published site, where Mintlify rewrote the cards' image prop into a CDN address - ([32a421a](https://github.com/koharu-rs/koharu/commit/32a421a1273e6ab49181c89740d3473601c6b712))
- Split the site into Guides, How it works, Reference, and Develop tabs with a How it works page on each stage, restyle it after Mintlify's own docs, fix what no longer matched the app, and give WinGet's package id - ([2ae5dce](https://github.com/koharu-rs/koharu/commit/2ae5dcecf718d9ecbbf30f328a77c2b27e5fb2ba))

### ⚙️ Miscellaneous Tasks

- *(docs)* Upgrade mint to 4.3.94, whose preview switches language - ([a9b0389](https://github.com/koharu-rs/koharu/commit/a9b0389a3d03c16bf20c270ef0ab8c3d67fee231))
- Build macOS without an explicit target again - ([45afa38](https://github.com/koharu-rs/koharu/commit/45afa38260d7e68197110335fa7d1dc351d80fa4))
- Save Rust caches from main only, give Test a cache apart from Lint's, build macOS for the release's target, and drop the bun caches - ([ec4c3dc](https://github.com/koharu-rs/koharu/commit/ec4c3dc6ae1fbd365651f8960d51b4a5f07de18b))

## [0.99.0](https://github.com/koharu-rs/koharu/compare/0.98.1..0.99.0) - 2026-11-25

### ⛰️  Features

- *(ui)* Check for updates from Help, answered in the update dialog, which is more compact and no longer focuses a link in its notes - ([f723e79](https://github.com/koharu-rs/koharu/commit/f723e7988ddc47c47906e72f536a62831859c0a1))

### 🐛 Bug Fixes

- *(pipeline,llm)* Log why a run or page fails, drop the older half of a full history, ask an overloaded provider up to nine times, and leave the page image out for a model that reads none - ([eef34b0](https://github.com/koharu-rs/koharu/commit/eef34b092cba12e1cc15e410f12e6d376d2c9c1a))
- *(runtime)* Download a Hugging Face file again when it breaks off, and wait longer before hf-hub gives up on a request - ([10e7a08](https://github.com/koharu-rs/koharu/commit/10e7a08e4fb46e3bbb355fcd3fd4cff62821d824))
- *(ui)* Center the title bar's logo on the menus' words - ([7b47f92](https://github.com/koharu-rs/koharu/commit/7b47f92beae55f3b50fa329477bc739053c604c9))

## [0.98.1](https://github.com/koharu-rs/koharu/compare/0.98.0..0.98.1) - 2026-11-25

### 🐛 Bug Fixes

- *(agent)* Run without a limit on model calls, fix corrections at two, and send a call to an unknown tool back to the model - ([8d5b7cb](https://github.com/koharu-rs/koharu/commit/8d5b7cbe07aaead7ec96c5ac00c216be72a57f0c))
- *(pipeline,llm)* Go past a page whose translation fails, which ended the whole run, and first ask again for one whose answer repeats itself or is blocked - ([3cf6b96](https://github.com/koharu-rs/koharu/commit/3cf6b9646035d8a778bc89f8e4991382fe3ab221))

### ⚙️ Miscellaneous Tasks

- Install LLVM for Windows bindings with the action rust-bindgen's CI uses, since choco passed without installing it while its feed was down - ([58af0aa](https://github.com/koharu-rs/koharu/commit/58af0aaa564f864a2357e4a38069306cbf86180e))

## [0.98.0](https://github.com/koharu-rs/koharu/compare/0.97.0..0.98.0) - 2026-11-25

### ⛰️  Features

- Set bold and italic in any font, faking a face it lacks, from the type bar and its shortcuts and into PSD - ([e924354](https://github.com/koharu-rs/koharu/commit/e92435418bfd1a7187ffe134684c3c585817bb77))

## [0.97.0](https://github.com/koharu-rs/koharu/compare/0.96.2..0.97.0) - 2026-11-25

### ⛰️  Features

- *(ui)* Keep the type bar on one row, running past the canvas when the canvas is narrower - ([64621ea](https://github.com/koharu-rs/koharu/commit/64621ea5eadbf77070f255d840a18ba73863e014))
- Set ruby over part of a text, and let the agent style and annotate parts of one, in project format 1.1.0 - ([62d0ac2](https://github.com/koharu-rs/koharu/commit/62d0ac2571d16ec2c900c71f407637d0dca362ac))

### 📚 Documentation

- Give the MCP address in the agent setup page, which the Agent panel no longer shows - ([f67226a](https://github.com/koharu-rs/koharu/commit/f67226aab971935ae6fb435aaa93552ca4fed5c7))

## [0.96.2](https://github.com/koharu-rs/koharu/compare/0.96.1..0.96.2) - 2026-11-25

### 🐛 Bug Fixes

- *(desktop)* Release winit's window state before calling Windows' input method, where a message it caused hung the app as its window first took focus ([#1542](https://github.com/koharu-rs/koharu/issues/1542)) - ([e1d7fbd](https://github.com/koharu-rs/koharu/commit/e1d7fbd19e5546417f90b9ece998df669a5ad928))

## [0.96.1](https://github.com/koharu-rs/koharu/compare/0.96.0..0.96.1) - 2026-11-25

### 🐛 Bug Fixes

- *(llm)* Wait for a provider's reply as long as it takes, which rig failed after five minutes of silence, as while a slow server read the agent's prompt - ([78c7151](https://github.com/koharu-rs/koharu/commit/78c71514a28b5fb294d4593729cb4fb2bc0af1f7))
- *(pipeline)* Stop a translation while it summarizes its conversation - ([b99856a](https://github.com/koharu-rs/koharu/commit/b99856a9242646549079c22f6ef3b9b7522d149a))

### 🧪 Testing

- *(renderer)* Size the long word's boxes by its own width, which a fixed 300 px is under three quarters of in CI's wider font for Arial, so it hyphenated - ([2018db4](https://github.com/koharu-rs/koharu/commit/2018db4165991d6489707c81b80bb875c7123262))

## [0.96.0](https://github.com/koharu-rs/koharu/compare/0.95.4..0.96.0) - 2026-11-25

### ⛰️  Features

- *(pipeline)* Bring a translation smaller than its page's up to it, by its balloon's margin or a wider frame outside one, outline text outside balloons, and hyphenate a long word where that keeps it a good deal larger ([#465](https://github.com/koharu-rs/koharu/issues/465)) - ([6140809](https://github.com/koharu-rs/koharu/commit/6140809dc75680c7858925afee4959384889deb5))

### 🐛 Bug Fixes

- *(agent)* Keep a local model's first request inside its context, with a layer's schema naming each type once, a project outline and get_page without what get_layer has, and Gemma's sliding window kept at its own length, where it was cached as long as the whole context - ([4b55dff](https://github.com/koharu-rs/koharu/commit/4b55dffaf97169bcf314516cbde4c4c201cad2cf))
- *(desktop)* Let an idle app rest on Linux, where a GLib source CEF's pump leaves behind kept the main thread at a whole CPU core - ([3210ba9](https://github.com/koharu-rs/koharu/commit/3210ba9d564dd4011aca8526682df867c8b0fe0f))
- *(ml)* Measure outlined lettering by its glyphs, whose outline was taken for the ink over dark art, inverting a translation's colours, and the art's dots for glyphs on a screentone, greying it - ([14b750d](https://github.com/koharu-rs/koharu/commit/14b750d417ee486869666f2bce95da8cac5c2ba5))
- *(ml)* Give a glyph two masks take in to the lettering whose box is nearer it, as clean-up left the last glyphs of a conjoined balloon's text, which were in neither mask - ([2cac72f](https://github.com/koharu-rs/koharu/commit/2cac72fa033bfe964c92c74da249781a794c518d))
- *(pipeline)* Letter a page at what its texts' rooms hold, even past its sources' size, which kept small text smaller ([#465](https://github.com/koharu-rs/koharu/issues/465)) - ([50bbb5a](https://github.com/koharu-rs/koharu/commit/50bbb5a277dbc21a77a57197de983e3205de8f72))
- *(pipeline)* Widen a small sound effect's frame to its source's size, and try every margin and frame in whole words before hyphenating ([#465](https://github.com/koharu-rs/koharu/issues/465)) - ([ec73a05](https://github.com/koharu-rs/koharu/commit/ec73a058969a9ead0ed2f1cb16f842b3042ab3f6))

## [0.95.4](https://github.com/koharu-rs/koharu/compare/0.95.3..0.95.4) - 2026-11-25

### 🐛 Bug Fixes

- *(ml)* Split a balloon moved or resized off whole pixels by its exact hull, where imageproc's cut the coordinates and could panic - ([67c01d6](https://github.com/koharu-rs/koharu/commit/67c01d6d55dddfabb9246d9bd280e033948de8d5))
- *(pipeline)* Frame a balloon's translation in the few smooth anchors that keep its shape, where its traced outline had one every few pixels - ([fd0544b](https://github.com/koharu-rs/koharu/commit/fd0544bba64ccbfe75a9c93b526d229947033547))
- *(runtime)* Run llama.cpp and stable-diffusion.cpp in turns on CUDA, and libtorch too on ROCm, where one spoiled the other's graph capture and ggml aborted the app - ([83af5a2](https://github.com/koharu-rs/koharu/commit/83af5a28b87408e79fc37e0e05f33074e8b7231d))

## [0.95.3](https://github.com/koharu-rs/koharu/compare/0.95.2..0.95.3) - 2026-11-25

### 🐛 Bug Fixes

- *(agent)* Send an empty properties object for tools without arguments, which LM Studio refuses a request without - ([432fbb9](https://github.com/koharu-rs/koharu/commit/432fbb981af921c348f68e70d36b37a0b9045965))

## [0.95.2](https://github.com/koharu-rs/koharu/compare/0.95.1..0.95.2) - 2026-11-25

### 🐛 Bug Fixes

- *(renderer)* Draw a zoomed-out image solid to its right and bottom edges, which faded where a halved level's side is odd - ([6a4fb67](https://github.com/koharu-rs/koharu/commit/6a4fb6789c214797e183b8fe4f5cea89cb6b7728))
- *(renderer)* Draw layers larger than vello_gpu's default of 4096 px, as a 5K canvas or a large page has, and rasters in 4096 px pieces - ([decab3e](https://github.com/koharu-rs/koharu/commit/decab3e4f9934c9565745032ef6f48820dde5419))

### ⚡ Performance

- *(desktop)* Draw page thumbnails at twice their size instead of shrinking the whole page - ([802473e](https://github.com/koharu-rs/koharu/commit/802473e1ac8c15c85d44303df8acba5089200193))
- *(renderer)* Upload an image once for all of a raster's pieces, and read each piece straight into place - ([93050f6](https://github.com/koharu-rs/koharu/commit/93050f69e8a5c59ca28245fbed282509b1e2d372))

## [0.95.1](https://github.com/koharu-rs/koharu/compare/0.95.0..0.95.1) - 2026-11-24

### 🐛 Bug Fixes

- *(gallery)* Show a signed-in Kindle account without its name, as Amazon's store page it was read from can be a robot check instead - ([547fc5d](https://github.com/koharu-rs/koharu/commit/547fc5dba06bf48e1d625b5420f3e52261cabbeb))

### 📚 Documentation

- Say where the log file is in troubleshooting, and keep RUST_LOG for more detailed logs - ([31c8090](https://github.com/koharu-rs/koharu/commit/31c80900aed28b54cd6ef311d649da364a1ec94f))

## [0.95.0](https://github.com/koharu-rs/koharu/compare/0.94.1..0.95.0) - 2026-11-24

### ⛰️  Features

- *(agent)* Let view_page show a page's scan alone, and a region of it enlarged (part of #1517) - ([6d61cb8](https://github.com/koharu-rs/koharu/commit/6d61cb8195a9a7142bf28657515733893ad0127a))
- *(canvas)* Show a page's scan alone with Show Original, changing nothing in the project (part of #1517) - ([387b954](https://github.com/koharu-rs/koharu/commit/387b954bbc094bf6064651ebde1c6bb4887947a7))
- *(canvas)* Draw a text block over text detection missed, and read or clean up one block from Story (part of #1517) - ([23fe490](https://github.com/koharu-rs/koharu/commit/23fe4901ece4a5345b2b78c63854f9bc012eac45))
- *(canvas)* Put a Remove stroke on the selected raster or clean-up, or on one new raster that stays selected for the next (part of #1517) - ([3c2ea40](https://github.com/koharu-rs/koharu/commit/3c2ea40ac760bf1e0a245c200f94468805cc993f))
- *(desktop)* Export to PDF, and export only the selected pages - ([2d882af](https://github.com/koharu-rs/koharu/commit/2d882afcf527b7d1a4aae1dd77c01f46a7412632))
- *(llm)* Ask OpenAI and xAI not to store replies - ([5369aa1](https://github.com/koharu-rs/koharu/commit/5369aa1e766a4cd4efba3a64f7d865786ac0e613))
- *(llm)* Update rig to 0.47, whose catalog has Claude Fable 5.2, GPT-6.2 and Gemini 4, and compact conversations its way, during an agent's run too - ([dc74e90](https://github.com/koharu-rs/koharu/commit/dc74e90a6a64282ebea170cf3db8263f592a625a))
- *(ui)* Switch between Layers and Story with F7, each scrolled to what's selected, saving a field's edit as it goes (part of #1517) - ([3ff8214](https://github.com/koharu-rs/koharu/commit/3ff8214bde7d1301365c66c4b59401c72e1b74ed))

### 🐛 Bug Fixes

- *(desktop)* Keep the cookies' key in a keychain item of Koharu's own, as macOS asked for the password of the one Chromium apps share ([#1393](https://github.com/koharu-rs/koharu/issues/1393)) - ([34ab775](https://github.com/koharu-rs/koharu/commit/34ab775e02466feddf5855a9184c7f41e370de47))
- *(llm)* Name Koharu on ChatGPT's sign-in page - ([596db8c](https://github.com/koharu-rs/koharu/commit/596db8cdd3f60c42df31b0090a7bac938f2daddd))
- *(llm)* Never run a local model's call its token limit cut off, and give its reply all the time it needs - ([63037c7](https://github.com/koharu-rs/koharu/commit/63037c77bd2d553e2ca83fc336b2ae02bd5a7387))
- *(llm)* Wait as long as a reply or its rate-limit headers ask, up to two minutes, send a request again whose connection was lost, and never one whose quota is spent - ([2870c37](https://github.com/koharu-rs/koharu/commit/2870c37be7d77a7af7d7ba3c5d7ed66dab3ecf4b))
- *(llm,pipeline)* Read a translation in a code fence or prose, and ask once more for one that doesn't fit its page - ([d06891e](https://github.com/koharu-rs/koharu/commit/d06891e68cea483c3c84c62b368be234b5aa7e87))
- *(ml)* Pad LaMa's input to a multiple of 128 on MPS, where libtorch keeps the graphs it compiles for each window size until Koharu runs out of memory ([#1295](https://github.com/koharu-rs/koharu/issues/1295)) - ([1672f93](https://github.com/koharu-rs/koharu/commit/1672f93caf8c624470f1f1ee9c6f732fd0af95eb))
- *(pipeline)* Fill each piece of a lettering's mask from its own paper, leave lines and art under it to the model, and find the balloon's pixels once (part of #1517) - ([43ea786](https://github.com/koharu-rs/koharu/commit/43ea786db2dfb4c38dde4e90f38058fe23adfa41))
- *(ui)* Keep the agent's conversation and the message being written through Settings and Read, until the project closes - ([ceafd09](https://github.com/koharu-rs/koharu/commit/ceafd09fd4753ab8937b87afe2a1a7fbbeef10cc))
- *(ui)* Drag a selected layer once, with those inside it, so layers move with their masks and a group keeps its layers ([#1529](https://github.com/koharu-rs/koharu/issues/1529)) - ([e69998c](https://github.com/koharu-rs/koharu/commit/e69998c1a87a4af6bdc33f22ecbf3d24a7f135c3))
- *(ui)* Delete a selected layer once, with those inside it, so a Shift range of layers and their masks no longer fails as not found ([#1529](https://github.com/koharu-rs/koharu/issues/1529)) - ([96f8130](https://github.com/koharu-rs/koharu/commit/96f81304b4bcdd74aeb45c9677abd1ee28814209))

### ⚙️ Miscellaneous Tasks

- Cancel the earlier Build, Lint and Test runs of a branch or pull request when a newer one starts - ([f2f01e4](https://github.com/koharu-rs/koharu/commit/f2f01e43213446bd8313b00058c14097e679e686))

## [0.94.1](https://github.com/koharu-rs/koharu/compare/0.94.0..0.94.1) - 2026-11-24

### 🐛 Bug Fixes

- *(canvas)* Cut nothing at a caret while typing, so Ctrl+X no longer deletes the character before it ([#1495](https://github.com/koharu-rs/koharu/issues/1495)) - ([635c639](https://github.com/koharu-rs/koharu/commit/635c639629315ca29f9b855b7618af04f752c54b))
- *(desktop)* Leave the keys an input method takes in a field to it, so PageUp and PageDown turn its candidates without scrolling the page ([#1514](https://github.com/koharu-rs/koharu/issues/1514)) - ([5a13f16](https://github.com/koharu-rs/koharu/commit/5a13f16ed6beb6aef07de3195d448d857b0bf2cc))
- *(gallery)* Keep a long chapter's project name within Linux's 255-byte file names, cutting the series first ([#1516](https://github.com/koharu-rs/koharu/issues/1516)) - ([ed745a2](https://github.com/koharu-rs/koharu/commit/ed745a238cf62a5122ad5c42857dc966524f65ce))
- *(pipeline)* Blur an edit's local tone differences without clamping, and leave out what the edit redrew - ([cb47e35](https://github.com/koharu-rs/koharu/commit/cb47e35994d4958bbac7913b93c812f99ace9ac4))
- *(pipeline)* Leave a locked text block as it is on a rerun, so no stage fails its page ([#1503](https://github.com/koharu-rs/koharu/issues/1503)) - ([3dbef8c](https://github.com/koharu-rs/koharu/commit/3dbef8ce3188381627e7dd290655c8c995f14628))
- *(scene)* Start a block's first translation in its source's place, whichever panel adds it ([#1494](https://github.com/koharu-rs/koharu/issues/1494)) - ([294e319](https://github.com/koharu-rs/koharu/commit/294e319bf1bd15f0fb52d87e606c33c0a98dc5f4))
- *(scene)* Count a block as translated only when its translation has visible text ([#1500](https://github.com/koharu-rs/koharu/issues/1500)) - ([e58b9c6](https://github.com/koharu-rs/koharu/commit/e58b9c6387ae967d048fd1b7425fca0ca0e97f4a))
- *(ui)* Refresh the thumbnail of each page a change names, not the shown page's ([#1496](https://github.com/koharu-rs/koharu/issues/1496)) - ([6c51328](https://github.com/koharu-rs/koharu/commit/6c51328e70d6b15b1c64246591e99d608d80fb8c))
- *(ui)* Show the stored preferences again after a save fails ([#1498](https://github.com/koharu-rs/koharu/issues/1498)) - ([08f4888](https://github.com/koharu-rs/koharu/commit/08f48886810b52ccd8553c309dd6c4fb6574a5f1))
- *(ui)* Fit or size each selected text in its own frame, a box or a path, from the type bar ([#1499](https://github.com/koharu-rs/koharu/issues/1499)) - ([baf9b1c](https://github.com/koharu-rs/koharu/commit/baf9b1c2963412e6de8b2a0c1cff60d652dade3c))

### ⚙️ Miscellaneous Tasks

- Update sponsors ([#1312](https://github.com/koharu-rs/koharu/issues/1312)) - ([b17d065](https://github.com/koharu-rs/koharu/commit/b17d0657b57afa0db4734dc5f6e0e7ecd770f737))
- Remove standalone Kindle script - ([b4e87c0](https://github.com/koharu-rs/koharu/commit/b4e87c006ebc0cf63d3cfcb693e13bf501ff6b7f))

## [0.94.0](https://github.com/koharu-rs/koharu/compare/0.93.0..0.94.0) - 2026-11-23

### ⛰️  Features

- *(ui)* Keep the tool, brush, processing choices, and start tab between runs - ([78d1c38](https://github.com/koharu-rs/koharu/commit/78d1c38c74e94d0254169f80639c0124d369493a))

### 🐛 Bug Fixes

- *(pipeline)* Empty libtorch's cache when models unload, which kept their memory until Koharu quit ([#1484](https://github.com/koharu-rs/koharu/issues/1484)) - ([8e725fb](https://github.com/koharu-rs/koharu/commit/8e725fbf89608a6f76a5f00031311e17c3a0f122))
- *(ui)* Let the mutation cache drop each send() command once it settles ([#1479](https://github.com/koharu-rs/koharu/issues/1479)) - ([547c291](https://github.com/koharu-rs/koharu/commit/547c291c0ab95f71bf434e76147ae6ae00036249))
- *(ui)* Run commands while the browser reports no network - ([b43358d](https://github.com/koharu-rs/koharu/commit/b43358da7f883d709164b866398bdf4e8586eec4))

### 🚜 Refactor

- *(gallery)* Keep the shelf and chapter readings in the interface - ([4d26193](https://github.com/koharu-rs/koharu/commit/4d26193615a7c2e139574431531007144fbcaf69))

### 📚 Documentation

- Add gallery and reader guides - ([db9de2c](https://github.com/koharu-rs/koharu/commit/db9de2cdde63e884a31d399dcd77c2017b17392a))

### ⚡ Performance

- *(desktop)* Render a PDF's pages in parallel and save them with the fast PNG encoder - ([6a2bbb1](https://github.com/koharu-rs/koharu/commit/6a2bbb15f0adea39df6e7f63d10956b03e34b989))

## [0.93.0](https://github.com/koharu-rs/koharu/compare/0.92.0..0.93.0) - 2026-11-23

### ⛰️  Features

- Read manga sites in a gallery, with a two-page reader - ([1cc4738](https://github.com/koharu-rs/koharu/commit/1cc47386c7e7cc58f9426ea37bed34d17786c6b4))

### 🧪 Testing

- *(ui)* Answer getReading in the fake desktop - ([fcad568](https://github.com/koharu-rs/koharu/commit/fcad5682a16dd3b1d48aab0230ad0a6b2d4117d3))

## [0.92.0](https://github.com/koharu-rs/koharu/compare/0.91.1..0.92.0) - 2026-11-22

### ⛰️  Features

- *(ml)* Update Hayai OCR to b00317e ([#1475](https://github.com/koharu-rs/koharu/issues/1475)) - ([491cabe](https://github.com/koharu-rs/koharu/commit/491cabec3c38a7e70e4cb1bc47f6f3f42609d4b9))

### 🐛 Bug Fixes

- *(ui)* Keep the detector threshold inputs inside their column in a narrow settings window - ([beaafaa](https://github.com/koharu-rs/koharu/commit/beaafaa3a76d02b3479955310d1007f42f35cd56))

## [0.91.1](https://github.com/koharu-rs/koharu/compare/0.91.0..0.91.1) - 2026-11-22

### 🐛 Bug Fixes

- *(linux)* Draw the window on a child X window of GTK's, so Koharu starts on NVIDIA under X11 - ([a142321](https://github.com/koharu-rs/koharu/commit/a142321f78d554339195c416be70706009f96a3e))

### 🎨 Styling

- *(linux)* Format the child window's input shape call - ([65557c9](https://github.com/koharu-rs/koharu/commit/65557c9ffab41de4e4f4f97ff8d4315cdc3de912))

## [0.91.0](https://github.com/koharu-rs/koharu/compare/0.90.3..0.91.0) - 2026-11-21

### ⛰️  Features

- *(linux)* Ship an AppImage again, packaged like the .deb so it runs on the host's own libraries - ([41d01b3](https://github.com/koharu-rs/koharu/commit/41d01b35897cdf3b4a5387f4edd33332a7f2949c))

### 🐛 Bug Fixes

- *(sentry)* Send reports over rustls, so Koharu no longer links the system's OpenSSL 3 - ([d1c5b2a](https://github.com/koharu-rs/koharu/commit/d1c5b2ab88443a1903fb58bf79facb887e044194))

## [0.90.3](https://github.com/koharu-rs/koharu/compare/0.90.2..0.90.3) - 2026-11-21

### 🐛 Bug Fixes

- *(desktop)* Restore macOS editing keys and shortcuts ([#1448](https://github.com/koharu-rs/koharu/issues/1448)) - ([9dc7458](https://github.com/koharu-rs/koharu/commit/9dc745854753b782f0cc8f4b21ddd47c7f799cec))

## [0.90.2](https://github.com/koharu-rs/koharu/compare/0.90.1..0.90.2) - 2026-11-21

### 🐛 Bug Fixes

- *(app)* Give real key presses their KeyboardEvent.code on Windows and Linux, so Delete, Backspace, and the arrow keys reach their shortcuts - ([22f4ec3](https://github.com/koharu-rs/koharu/commit/22f4ec300c675a374931e5b7a7929c4ae250eeba))

## [0.90.1](https://github.com/koharu-rs/koharu/compare/0.90.0..0.90.1) - 2026-11-21

### 🐛 Bug Fixes

- *(ui)* List layers topmost first, as Photoshop's Layers panel does, with drags placing a row above or below where they're aimed - ([4828216](https://github.com/koharu-rs/koharu/commit/48282164755eeb691991c5db9d94ef09eb9140af))

## [0.90.0](https://github.com/koharu-rs/koharu/compare/0.89.0..0.90.0) - 2026-11-21

### ⛰️  Features

- *(app)* Move the selection with the arrow keys ([#1433](https://github.com/koharu-rs/koharu/issues/1433)) - ([7ef59c5](https://github.com/koharu-rs/koharu/commit/7ef59c5ad7930ff8617276c148a0b243515b1bae))
- *(canvas)* Mark a text that runs past its frame with Photoshop's overflow mark on its top-left corner or beside its Story number, and draw Story's numbers over the handles - ([3ba5ece](https://github.com/koharu-rs/koharu/commit/3ba5eceead1ed9144ba4396a7b43b5b4891ace77))
- *(llm)* Give an OpenAI-compatible server's context length in Settings, so the translation conversation summarizes earlier pages before it overflows - ([83ec928](https://github.com/koharu-rs/koharu/commit/83ec928e0e62f7ca483d9ed9cd3a9d50d681f03b))
- *(ui)* Show recently used colors in the color well ([#989](https://github.com/koharu-rs/koharu/issues/989)) - ([96a1665](https://github.com/koharu-rs/koharu/commit/96a1665379227b2bafbfb6fddead2fcbdf5bf4f2))

### 🐛 Bug Fixes

- *(llm)* Separate generated reasoning from structured answers ([#1461](https://github.com/koharu-rs/koharu/issues/1461)) - ([0e8963a](https://github.com/koharu-rs/koharu/commit/0e8963af38177c4be8ca80089df3250c85cb7682))
- *(ml)* Run LaMa's final convolution in row bands while cuDNN is off, so PyTorch's native kernel unfolds at most 256 MiB at a time on Windows ROCm - ([6f90b46](https://github.com/koharu-rs/koharu/commit/6f90b46ad483ae83333b9fa777eda02db528261f))
- *(renderer)* Report running out of GPU memory over the validation errors it causes, and keep no texture the GPU had no memory for - ([97b3776](https://github.com/koharu-rs/koharu/commit/97b37768b86c06fd071241a19d8035778c718cd7))
- *(ui)* Let the color well's hex field take a code typed past its shorthand - ([3003c1c](https://github.com/koharu-rs/koharu/commit/3003c1cb2224aea85ba8233e67bef5eb62ddbbfc))
- *(ui)* Bundle Noto Sans variable font ahead of Noto Sans CJK ([#1462](https://github.com/koharu-rs/koharu/issues/1462)) - ([c3cafae](https://github.com/koharu-rs/koharu/commit/c3cafae465a7e021d4d2b82211c3d6f96f09fab6))
- *(ui)* Draw a typed font size exactly, turning its frame's fitting off, so texts set alike look alike - ([6dd120a](https://github.com/koharu-rs/koharu/commit/6dd120a28faf6d1c17e0f0430238cb1941b71c76))

### 🚜 Refactor

- *(llm)* Split the local engine into loading, prefix reuse, and token picking, move the wire out of local/mod.rs, and read where reasoning starts by one rule - ([f10adb2](https://github.com/koharu-rs/koharu/commit/f10adb267c68509eda4cbc74bb1ed41d9e319841))
- *(renderer)* Rename Gpu::checked to Gpu::catch - ([c371e9a](https://github.com/koharu-rs/koharu/commit/c371e9ad604564e985a0f134925eb6e558d66883))
- *(ui)* Rebuild the interface on React Query and Base UI, with favorite fonts, project search, and each page's translated tally - ([2579346](https://github.com/koharu-rs/koharu/commit/2579346280da62c97ca81992f1f5764aeda23cac))
- Restore VENDORS with list_models and list_vendors taking no parameters, and keep each vendor's sign-in, server, and context window traits in the interface - ([82625c8](https://github.com/koharu-rs/koharu/commit/82625c8afab806e980684d21f81be9acf99f13ab))
- Keep the vendor list and what each takes in the interface, list models and stored credentials for the vendors it names, and drop VENDORS, SERVERS, SIGN_INS, and CONTEXT_WINDOWS - ([e7d8039](https://github.com/koharu-rs/koharu/commit/e7d8039c99bfad53793549f485b65c152307447d))

## New Contributors ❤️

* @ZenoArrows made their first contribution in [#989](https://github.com/koharu-rs/koharu/pull/989)
* @petmav made their first contribution in [#1433](https://github.com/koharu-rs/koharu/pull/1433)
* @hiranaka99 made their first contribution in [#1461](https://github.com/koharu-rs/koharu/pull/1461)
* @Remilya made their first contribution in [#1462](https://github.com/koharu-rs/koharu/pull/1462)

## [0.89.0](https://github.com/koharu-rs/koharu/compare/0.88.0..0.89.0) - 2026-11-20

### ⛰️  Features

- *(models)* Make Hayai OCR the default recognizer with its new 512-patch budget, and pin Hayai, manga-ocr-ar, Koharu Layout HighRes and Qwen 3.8 27B to their latest commits - ([9eac4b0](https://github.com/koharu-rs/koharu/commit/9eac4b066a05eb2ad3d329270ffbff780a816135))

### 🐛 Bug Fixes

- *(pipeline)* Eliminate rows in the tone solver by iterator, as clippy's needless_range_loop requires - ([c19c7d4](https://github.com/koharu-rs/koharu/commit/c19c7d4a0d1da09ef629d3005f13584afedd98dd))

## [0.88.0](https://github.com/koharu-rs/koharu/compare/0.87.0..0.88.0) - 2026-11-20

### ⛰️  Features

- *(inpaint)* Clean up and fill with FLUX.3 and Qwen-Image by a reference edit of each window, kept whole under the mask, and drop their masked inpaint - ([c1ce1c4](https://github.com/koharu-rs/koharu/commit/c1ce1c47b115d9e9f0f33533696b4186b0312fcf))

### 🐛 Bug Fixes

- *(bindgen)* Give the reason a library does not open, such as a missing glibc version, which libloading 0.9 keeps in the source of its "dlopen failed" - ([4237b8d](https://github.com/koharu-rs/koharu/commit/4237b8ddc618abf915a9b5d4aa673a245f69ea56))
- *(ml)* Restore the flux3_klein bench and the diffusers module, which 4e602eca deleted by mistake - ([b21c917](https://github.com/koharu-rs/koharu/commit/b21c9176fe0b06c37a1831fea18394d1e996e3ef))
- *(runtime)* Load llama.cpp b12565, stable-diffusion.cpp and the shim from releases built on Ubuntu 24.04, as the ones built on 26.04 needed glibc 2.43 - ([f020bc2](https://github.com/koharu-rs/koharu/commit/f020bc2957f03d6961a25d41a95e1423cba53545))
- *(runtime)* Address an AMD GPU on Linux by the target HSA_OVERRIDE_GFX_VERSION gives it, which ROCm lists it and loads kernels by, instead of finding no GPU with its own - ([4e602ec](https://github.com/koharu-rs/koharu/commit/4e602ecaa613a4b7e43d7b3d4e3471c6c12b75e3))
- *(ui)* Move the react-colorful pin to omgovich/react-colorful#246 as reviewed - ([6ce622d](https://github.com/koharu-rs/koharu/commit/6ce622de8843139e5e8909daa0567279e6602671))

### 🚜 Refactor

- *(runtime)* Simplify the Linux GPU probe and drop its test - ([c5dccd1](https://github.com/koharu-rs/koharu/commit/c5dccd154c1bc3fc3c11f2484ea80db89602eb76))

## [0.87.0](https://github.com/koharu-rs/koharu/compare/0.86.4..0.87.0) - 2026-11-20

### ⛰️  Features

- *(diffusion)* Replace Qwen-Image 2.1 with its Turbo, cache steps and tile the VAE in every diffusion model, let sd.cpp pick its kernels, and stop a fill under way - ([36126c8](https://github.com/koharu-rs/koharu/commit/36126c8ff271c78afecf9db8cb75c98f4b345e08))

### 🐛 Bug Fixes

- *(config)* Read a value that doesn't read, such as a removed model's id, as its default instead of failing the section - ([ada165a](https://github.com/koharu-rs/koharu/commit/ada165a7e54b9b975f3492524e53b55bc043796b))
- *(pipeline)* Make the models' GPU current on every call, as libtorch's attention picks its kernel by the current device and on a second GPU ran its math fallback over the whole score matrix ([#1408](https://github.com/koharu-rs/koharu/issues/1408)) - ([5f6b48a](https://github.com/koharu-rs/koharu/commit/5f6b48a138d95687fdc162bf3122406717f78a29))
- *(runtime)* Keep AOTriton's kernels from the HIP libtorch archive, which the store dropped as no library, failing every fused attention as an invalid kernel image ([#1408](https://github.com/koharu-rs/koharu/issues/1408)) - ([1c5c6f7](https://github.com/koharu-rs/koharu/commit/1c5c6f7f09206ce27f20f6fcf7add1f744787fed))

### 🚜 Refactor

- *(ml)* Remove MOSS-Image, which sd.cpp can't edit with and which invents lettering - ([e68cdff](https://github.com/koharu-rs/koharu/commit/e68cdff059d31299bb9cc4619a8d1887fbdc6a12))

## [0.86.4](https://github.com/koharu-rs/koharu/compare/0.86.3..0.86.4) - 2026-11-19

### 🐛 Bug Fixes

- *(desktop)* Exit a second launch quietly and bring the open window forward, on a tauri fork pin (RUST-F0) - ([3d7c42a](https://github.com/koharu-rs/koharu/commit/3d7c42afcfe86cc42704664e9c5663e2d9feb30a))
- *(desktop)* Make the window's surface again once it's lost or left unconfigured, which failed every frame after - ([7ca020b](https://github.com/koharu-rs/koharu/commit/7ca020bd0121c183391823b2281a69ceb03a4f9d))
- *(diffusion)* Say why stable-diffusion.cpp failed, from what it logged during the call, such as the memory a step needed and the memory free - ([b7fe480](https://github.com/koharu-rs/koharu/commit/b7fe48002cea7e8b8e9dead7bba893d70b2ce50c))
- *(ml)* Stop layout detection crashing on a 1x1 glyph mask, with imageproc pinned to image-rs/imageproc#824 - ([daaa6b5](https://github.com/koharu-rs/koharu/commit/daaa6b5e78658733ade1b8727b84044c64ed2f50))
- *(pipeline)* Empty libtorch's cache only while a model is loaded, since opening a project before one panicked calling libtorch unloaded ([#1408](https://github.com/koharu-rs/koharu/issues/1408)) - ([fcfdfb0](https://github.com/koharu-rs/koharu/commit/fcfdfb03fe5ca17f80310d2a5b13046426c567b6))
- *(pipeline)* Stop a model load when the runtime shuts down, which panicked on exit mid-download (RUST-R8) - ([9564410](https://github.com/koharu-rs/koharu/commit/9564410f366d77d2d8ecadf01528c7074dbf576a))
- Pin the tauri fork commit that compares CEF's exit code as a c_int, which broke the Linux build - ([bc30f60](https://github.com/koharu-rs/koharu/commit/bc30f600c66dc1af7a93158a145dbc1e9626e28b))
- Keep projects and the store in the user's local data folder when the install folder isn't writable, as in a per-machine install under Program Files - ([7f6d924](https://github.com/koharu-rs/koharu/commit/7f6d92404f5f9f0e8ec22f1f04fa3ee19db252dd))

### 🚜 Refactor

- *(diffusion)* Move to stable-diffusion.cpp master-1106's C API, failing with its status and reason instead of reading its log - ([c219218](https://github.com/koharu-rs/koharu/commit/c219218ba8a953a4489aac8dfafd50cdbe83200c))
- Decide Koharu's root once in koharu-runtime, for the store and the projects beside it - ([d3beae7](https://github.com/koharu-rs/koharu/commit/d3beae78acea272bf2a505b02aa70aa8fd45f4e8))

### ⚙️ Miscellaneous Tasks

- Upload to release-please's release by id, which kept tauri-action from emptying its notes - ([4d4251b](https://github.com/koharu-rs/koharu/commit/4d4251b254bfbdfa82f54e1460fb7de50643a46a))

## [0.86.3](https://github.com/koharu-rs/koharu/compare/0.86.2..0.86.3) - 2026-11-19

### 🐛 Bug Fixes

- *(runtime)* Load HIP libtorch with AOTriton's fused attention, from libtorch.2 and koharu.3 ([#1408](https://github.com/koharu-rs/koharu/issues/1408)) - ([c366a12](https://github.com/koharu-rs/koharu/commit/c366a1268ea37515922c01fd02e81777d357425d))

### ⚙️ Miscellaneous Tasks

- Let release-please write the release notes, without the version heading - ([cb5991a](https://github.com/koharu-rs/koharu/commit/cb5991ab96595f45b5c68280df9da1bd9ebc1787))

## [0.86.2](https://github.com/koharu-rs/koharu/compare/0.86.1..0.86.2) - 2026-11-19

### 🐛 Bug Fixes

- *(pipeline)* Empty libtorch's cache when the last run ends, which grew with each page and stayed until the next model load ([#1408](https://github.com/koharu-rs/koharu/issues/1408)) - ([c60ea08](https://github.com/koharu-rs/koharu/commit/c60ea084358b52dd101660358fb33299f7c8dff9))
- *(renderer)* Keep uploaded images' textures within 256 MiB, which grew with every page viewed up to the 2 GiB retained cache ([#1408](https://github.com/koharu-rs/koharu/issues/1408)) - ([fbe36bd](https://github.com/koharu-rs/koharu/commit/fbe36bd9fe5bae6a882bef50dc7cd76c98de0abe))
- Draw on a new GPU once the last is lost, instead of panicking in vello_gpu on the lost one ([#1408](https://github.com/koharu-rs/koharu/issues/1408)) - ([4ef5b6f](https://github.com/koharu-rs/koharu/commit/4ef5b6fcaa4a2b8a7d68b3650f337dd2114deab2))
- Keep the GPU when a Windows Vulkan frame waits past 1 s, on a wgpu pin with a fix for gfx-rs/wgpu#9029 ([#1408](https://github.com/koharu-rs/koharu/issues/1408)) - ([8630a25](https://github.com/koharu-rs/koharu/commit/8630a25338ed6ac20e263d31d8956a3d83b764d1))

## [0.86.1](https://github.com/koharu-rs/koharu/compare/0.86.0..0.86.1) - 2026-11-19

### 🐛 Bug Fixes

- *(renderer)* Grow text borders and synthetic bold by a stroke instead of kurbo's expand_path, which spikes and shrinks on some fonts' curves ([#1073](https://github.com/koharu-rs/koharu/issues/1073)) - ([3338dcd](https://github.com/koharu-rs/koharu/commit/3338dcdee583b420e7546546a667836a7119c299))
- *(ui)* Save the colour a quick drag ends on, on a react-colorful pin with omgovich/react-colorful#246 ([#866](https://github.com/koharu-rs/koharu/issues/866)) - ([4d446cf](https://github.com/koharu-rs/koharu/commit/4d446cfd0100a60a604279e759849ed1a80ac63f))

## [0.86.0](https://github.com/koharu-rs/koharu/compare/0.85.7..0.86.0) - 2026-11-19

### ⛰️  Features

- *(desktop)* Render the page at its monitor's refresh rate instead of 60 fps - ([87c59d2](https://github.com/koharu-rs/koharu/commit/87c59d2540f74db44e60bcc2c01245b167ce31cc))

### 🐛 Bug Fixes

- Scale Linux windows by the font DPI KDE sets for fractional scales, on a winit-gtk4 pin with tauri-apps/winit-gtk4#5 ([#1425](https://github.com/koharu-rs/koharu/issues/1425)) - ([830755f](https://github.com/koharu-rs/koharu/commit/830755fb0f4b5f869e5c64496c157de83b17d15b))

### 🚜 Refactor

- *(ml)* Keep the layout model's attention chunk size inside attention() - ([73ddb00](https://github.com/koharu-rs/koharu/commit/73ddb008a3898b2d15a7b4a741bc4a808a6b5599))

### ⚙️ Miscellaneous Tasks

- Install LLVM 22.1.8 for Windows bindings instead of Visual Studio's libclang - ([cf9b160](https://github.com/koharu-rs/koharu/commit/cf9b160048e3e7f56364b5a31684a53b96be52e1))
- Generate Windows bindings with Visual Studio's own libclang - ([fd62692](https://github.com/koharu-rs/koharu/commit/fd626928486fb295ca8126993b43c6396c41549d))

## [0.85.7](https://github.com/koharu-rs/koharu/compare/0.85.6..0.85.7) - 2026-11-19

### 🐛 Bug Fixes

- *(ml)* Run the layout model's attention by query chunks where libtorch falls back to math, as on AMD RDNA ([#1408](https://github.com/koharu-rs/koharu/issues/1408)) - ([b40f665](https://github.com/koharu-rs/koharu/commit/b40f665d5cfeeb184edbc4c416d6b69c04efc00d))
- Draw Linux windows from copied frames, start GL only without Vulkan, and fail GPU reads instead of crashing ([#1414](https://github.com/koharu-rs/koharu/issues/1414)) - ([1ec7949](https://github.com/koharu-rs/koharu/commit/1ec79492b3274a204bc6c1af710e2554b1d7d92f))

## [0.85.6](https://github.com/koharu-rs/koharu/compare/0.85.5..0.85.6) - 2026-11-18

### 🐛 Bug Fixes

- *(ml)* Walk Hayai OCR's decoder layers by iterator, as clippy requires - ([38af15d](https://github.com/koharu-rs/koharu/commit/38af15d679961de0c4892de04a53444239715d68))
- *(release)* Bundle Windows without CEF's dxil.dll, which CEF 156 no longer ships - ([090cb8f](https://github.com/koharu-rs/koharu/commit/090cb8f7e9269ae9bfc25443be922084f598be9a))

## [0.85.5](https://github.com/koharu-rs/koharu/compare/0.85.4..0.85.5) - 2026-11-18

### 🐛 Bug Fixes

- *(desktop)* Take CEF's shared frames through cef 156's importer, on tauri's CEF 156 bump ([#1414](https://github.com/koharu-rs/koharu/issues/1414)) - ([6a7b994](https://github.com/koharu-rs/koharu/commit/6a7b9948df2ff9e4d5266b0895585a672beaeaef))

## [0.85.4](https://github.com/koharu-rs/koharu/compare/0.85.3..0.85.4) - 2026-11-18

### 🐛 Bug Fixes

- *(ui)* Offer the target languages 0.83 did again, Persian among them ([#1418](https://github.com/koharu-rs/koharu/issues/1418)) - ([e8c58d0](https://github.com/koharu-rs/koharu/commit/e8c58d01ed7c4e768bfd796311b44e717fcfa2c1))

## [0.85.3](https://github.com/koharu-rs/koharu/compare/0.85.2..0.85.3) - 2026-11-18

### 🐛 Bug Fixes

- *(llm)* Ask ChatGPT for the models Codex 0.170.0 offers, so GPT-6.2 Sol and Astra are listed - ([484d5cf](https://github.com/koharu-rs/koharu/commit/484d5cfcb6457336a413d8859f79c8a3ff91a285))

## [0.85.2](https://github.com/koharu-rs/koharu/compare/0.85.1..0.85.2) - 2026-11-17

### 🐛 Bug Fixes

- Let Remove and Generative Fill sample the page as drawn, without its lettering - ([654050e](https://github.com/koharu-rs/koharu/commit/654050e4af3234d3f265c107460a9e88b474b6c9))

## [0.85.1](https://github.com/koharu-rs/koharu/compare/0.85.0..0.85.1) - 2026-11-17

### 🐛 Bug Fixes

- *(desktop)* Scroll the wheel the right way on Linux - ([a86d415](https://github.com/koharu-rs/koharu/commit/a86d41566baa3fd8528b652adf2fed4648724a9f))
- *(linux)* Build the packages on Ubuntu 24.04 and depend on GTK 4 - ([aebe705](https://github.com/koharu-rs/koharu/commit/aebe70539de9bfe14c26055f8358caa9668f853d))

## [0.85.0](https://github.com/koharu-rs/koharu/compare/0.84.0..0.85.0) - 2026-11-17

### ⛰️  Features

- Turn reasoning off from the translator's and the agent's reasoning menus - ([19f487e](https://github.com/koharu-rs/koharu/commit/19f487ecb29387800ea5175380257f1fc2c608c8))

### 🐛 Bug Fixes

- *(canvas)* Move Story's frame and number with a dragged text - ([bfc85ac](https://github.com/koharu-rs/koharu/commit/bfc85ac2404c017df3329f2b2807fe4db468172c))
- *(llm)* Let a hosted model newer than rig's catalog read page images - ([f1518cf](https://github.com/koharu-rs/koharu/commit/f1518cf7a5508beefad169392ebab500071f0cc5))
- Shrink Auto-sized text past half its size until it fits, and show and set Auto on balloon text - ([234c5e6](https://github.com/koharu-rs/koharu/commit/234c5e6e0e9aec5fa0bff51ca2b3dc36191eb550))

## [0.84.0](https://github.com/koharu-rs/koharu/compare/0.83.5..0.84.0) - 2026-11-17

### ⚠️ Breaking Changes

- A project is now one `.khr` file. Projects saved by 0.83 and earlier, as `.khrproj` folders, don't open in 0.84 - ([17eadd3](https://github.com/koharu-rs/koharu/commit/17eadd32c619a814dc99832b10384827aca44da7))
- The models changed: Koharu Layout HighRes replaces Koharu Layout RF-DETR Seg 2XL for detection, and Manga OCR, PaddleOCR-VL, AOT inpainting, FLUX.2 Klein, and RORem are gone - ([15914d7](https://github.com/koharu-rs/koharu/commit/15914d76c868598635f2b3cf58bb4b48ac6ac794), [95e5481](https://github.com/koharu-rs/koharu/commit/95e5481079a74318cf5743f79cc645fbbc491e46), [af76409](https://github.com/koharu-rs/koharu/commit/af7640919ac58f6d43a36d3899649566e94214f1))
- AppImage packages are no longer built - ([#1192](https://github.com/koharu-rs/koharu/issues/1192))

### ⛰️  Features

#### Editor

- A new desktop app on Tauri 3 draws pages on a native canvas under the interface, so panning, zooming, and scrolling stay smooth - ([08f0f05](https://github.com/koharu-rs/koharu/commit/08f0f0598cf8e4f4ad4eb46640f92722a75dca7e), [021264a](https://github.com/koharu-rs/koharu/commit/021264a2a0cb6198fecbf207784917a76b7b710b))
- Edit as in Photoshop: type into texts on the canvas and style the selected characters from the type bar beside them, reshape a text's frame with Direct Selection, and step back through a History window - ([6b818fb](https://github.com/koharu-rs/koharu/commit/6b818fb5b95c7f0b0e33900302a33249ffe07292), [03a5ac0](https://github.com/koharu-rs/koharu/commit/03a5ac039543c7a023b3dd239e409243aa6f86e7))
- Mark areas with the Rectangular Marquee (M) and Lasso (L), and fill them with Generative Fill after a prompt, using its own model, FLUX.3 Klein by default. Edit → Unload Models frees the GPU - ([af76409](https://github.com/koharu-rs/koharu/commit/af7640919ac58f6d43a36d3899649566e94214f1), [7870381](https://github.com/koharu-rs/koharu/commit/7870381442bd9f3a9dd6b9052502b761b2655530))
- Full-height Layers, Story, and Agent tabs. Story lists every page's texts, numbers them on the canvas in reading order, and translates or deletes a single text - ([03a5ac0](https://github.com/koharu-rs/koharu/commit/03a5ac039543c7a023b3dd239e409243aa6f86e7), [0f787e5](https://github.com/koharu-rs/koharu/commit/0f787e5784d98795aff76851e1203ca62f7052ff), [7325be5](https://github.com/koharu-rs/koharu/commit/7325be5b5acf81e45210314e2e6a6cbc823a44db), [c64e6b6](https://github.com/koharu-rs/koharu/commit/c64e6b6262b961dcfd74de5c8cf23fd43e7b75d6))
- Run one stage on one page from its menu or a right-click, and confirm before deleting a page - ([2c533c6](https://github.com/koharu-rs/koharu/commit/2c533c6e768168af80a3dc1694bb718f1753cb35))
- Select layers with a rectangle, size the pen to the image's resolution, and keep the brush colour and size on the tool rail - ([#1148](https://github.com/koharu-rs/koharu/issues/1148), [#1134](https://github.com/koharu-rs/koharu/issues/1134), [6376fca](https://github.com/koharu-rs/koharu/commit/6376fca5ab8a0768b05349cb905a8b234e04b4fa))

#### Agent and providers

- The Agent pane works as a chat, with folded thinking and tool calls, the model and its reasoning in the composer, and New chat - ([dd91356](https://github.com/koharu-rs/koharu/commit/dd91356a649e2cf727fd622b609c459b0be3b060), [db21610](https://github.com/koharu-rs/koharu/commit/db21610dd490d3d3d5d3eb615519c4bdb154a2af))
- Pick a model from a menu grouped by vendor, with search and the keyboard - ([a1eefdc](https://github.com/koharu-rs/koharu/commit/a1eefdcf824ba5de07ece0083a5d0cade91f9160))
- Connect any OpenAI-compatible server, and sign in with a ChatGPT or Grok plan - ([7884d06](https://github.com/koharu-rs/koharu/commit/7884d06611fcf3c7aae7ec0dfcf45e556a72b86f), [9c5a2e6](https://github.com/koharu-rs/koharu/commit/9c5a2e6d462029b42a3ebdd2781c370cf6cee164))

#### Pipeline

- The layout model gives each text its balloon and the room it can fill, and lettering fits whole words on one axis - ([e8ea79a](https://github.com/koharu-rs/koharu/commit/e8ea79a194cf28586f7dcd297e0daa7cf835117e), [f72997e](https://github.com/koharu-rs/koharu/commit/f72997e45280ee138bae03c483f239f342a074b4))
- Translation can see the page and reason first, adds your instructions to Koharu's own system prompt, and runs locally on Index-Translate - ([f72997e](https://github.com/koharu-rs/koharu/commit/f72997e45280ee138bae03c483f239f342a074b4), [b0b481c](https://github.com/koharu-rs/koharu/commit/b0b481c65e6ee5c6c578b1c88339e338b6993b1e), [7baa5d1](https://github.com/koharu-rs/koharu/commit/7baa5d10896014704819edef55d2f5c8b2d320e3))
- OCR runs on manga-ocr-ar, Baberu OCR, or Hayai OCR v2.7, and inpainting on LaMa, FLUX.3 Klein, MOSS-Image, or Qwen-Image 2.1 - ([95e5481](https://github.com/koharu-rs/koharu/commit/95e5481079a74318cf5743f79cc645fbbc491e46), [ff9d1fa](https://github.com/koharu-rs/koharu/commit/ff9d1fae2e9602bebcab5e8dff79971329f3f0ce), [15914d7](https://github.com/koharu-rs/koharu/commit/15914d76c868598635f2b3cf58bb4b48ac6ac794), [f72997e](https://github.com/koharu-rs/koharu/commit/f72997e45280ee138bae03c483f239f342a074b4))
- Sound effects are erased with balloon outlines kept, and a translated one without an outline gets a stroke - ([87f1d95](https://github.com/koharu-rs/koharu/commit/87f1d950938a70134f701b6a3d5be6315644bfdc), [d7745c0](https://github.com/koharu-rs/koharu/commit/d7745c02f2a9dc51b2428416d50f6b6db650bb2c))

#### Typesetting

- Pages render with Vello, and vertical Japanese and Chinese follow JLREQ and CLREQ: marks are centred by their ink, numbers of one or two digits stand upright, and a line opening with a bracket starts level with the others - ([ccea15e](https://github.com/koharu-rs/koharu/commit/ccea15e88fa57d335a36a000fe03cf9f8dcd42dd), [91c0b24](https://github.com/koharu-rs/koharu/commit/91c0b241a45b665dd38dc9cd324143315889f0e9), [77955b7](https://github.com/koharu-rs/koharu/commit/77955b7e7ede8aa7721b7f19634543ab83621183))
- A word too wide for its line is hyphenated before the text shrinks - ([d6d76e7](https://github.com/koharu-rs/koharu/commit/d6d76e7b580d08e499bfbeb6ff6ce2126265f988))

#### Languages

- French, Arabic, and Wu Chinese interface translations - ([#1183](https://github.com/koharu-rs/koharu/issues/1183), [#1275](https://github.com/koharu-rs/koharu/issues/1275), [#1237](https://github.com/koharu-rs/koharu/issues/1237))

### 🐛 Bug Fixes

- Text in a lopsided balloon no longer shrinks into one corner - ([d298173](https://github.com/koharu-rs/koharu/commit/d2981739319d0dd2f77a2b00401893a3aa375f80))
- A vertical mark whose font has no vertical form turns sideways, and Chinese commas and full stops sit centred in their cells - ([5297507](https://github.com/koharu-rs/koharu/commit/52975072e9c1077984e8e0845e6937370c0b05cc))
- The input method works on the canvas, a wheel notch scrolls as far as in Chrome, and the window opens at its configured size - ([6fd761f](https://github.com/koharu-rs/koharu/commit/6fd761fadfaf0731f71115f0249cd32900ea50d5), [388fbb8](https://github.com/koharu-rs/koharu/commit/388fbb86b65e4c159f85dd00a393a3f1fbe333f2), [48f9578](https://github.com/koharu-rs/koharu/commit/48f9578d990ffac4f552471e78650e3e99dfde8a))
- Activity names the page a failed run failed on - ([5cd00d1](https://github.com/koharu-rs/koharu/commit/5cd00d1a8d0319778fd18e2ccd33f990dfad6490))

## New Contributors ❤️

* @roorem10 made their first contribution in [#1288](https://github.com/koharu-rs/koharu/pull/1288)
* @SwetaKumari7 made their first contribution in [#1148](https://github.com/koharu-rs/koharu/pull/1148)
* @nekojin116 made their first contribution in [#1275](https://github.com/koharu-rs/koharu/pull/1275)
* @iliyasalve made their first contribution in [#1183](https://github.com/koharu-rs/koharu/pull/1183)
* @SevenIndirecto made their first contribution in [#1168](https://github.com/koharu-rs/koharu/pull/1168)

## [0.83.5](https://github.com/koharu-rs/koharu/compare/0.83.4..0.83.5) - 2026-09-22

### 🐛 Bug Fixes

- *(ci)* Recover incomplete release asset uploads - ([19430a0](https://github.com/koharu-rs/koharu/commit/19430a0810f83b0eb2f85045968301557c27ea8b))


## [0.83.4](https://github.com/koharu-rs/koharu/compare/0.83.3..0.83.4) - 2026-09-17

### 🐛 Bug Fixes

- *(deps)* Align gpu-allocator Windows bindings - ([19197a7](https://github.com/koharu-rs/koharu/commit/19197a77481d4a36e2091dec163014886ff6743f))


## [0.83.3](https://github.com/koharu-rs/koharu/compare/0.83.2..0.83.3) - 2026-09-16

### 🐛 Bug Fixes

- *(desktop)* Force X11 ozone platform for Linux CEF ([#1110](https://github.com/koharu-rs/koharu/issues/1110)) - ([c1e9d23](https://github.com/koharu-rs/koharu/commit/c1e9d23e25e6568f53b827a82a91994467adede9))


## [0.83.2](https://github.com/koharu-rs/koharu/compare/0.83.1..0.83.2) - 2026-09-15

### 🐛 Bug Fixes

- *(app)* Skip Windows store configuration in debug builds - ([3cb9791](https://github.com/koharu-rs/koharu/commit/3cb979116485d9a7deb59ee54f0fae6b48bb4274))
- *(canvas)* Preserve authored text rotation - ([6d53328](https://github.com/koharu-rs/koharu/commit/6d5332817c96e493b14c6d6915881e078d968ea9))
- *(renderer)* Preserve joined balloon text placement - ([b5f3c41](https://github.com/koharu-rs/koharu/commit/b5f3c41c589431a34c9c148074a057f7c176746f))
- *(translator)* Cache model-listing client with five-second timeout ([#1103](https://github.com/koharu-rs/koharu/issues/1103)) - ([bc1a51b](https://github.com/koharu-rs/koharu/commit/bc1a51b67e50612a8dcbe00827ce22746c988d11))


## [0.83.1](https://github.com/koharu-rs/koharu/compare/0.83.0..0.83.1) - 2026-09-15

### 🐛 Bug Fixes

- *(ci)* Install GTK 4 for Tauri v3 - ([7c34594](https://github.com/koharu-rs/koharu/commit/7c34594560f406098372f8a1867a700db6a2d938))

### ⚙️ Miscellaneous Tasks

- Remove Atlas Cloud provider and sponsorship - ([9e8698b](https://github.com/koharu-rs/koharu/commit/9e8698be9c85a4446cc99a3c310a24ec0a720ea7))


## [0.83.0](https://github.com/koharu-rs/koharu/compare/0.82.1..0.83.0) - 2026-09-14

### ⛰️  Features

- *(activity)* Name the page a pipeline run is working on ([#1041](https://github.com/koharu-rs/koharu/issues/1041)) - ([1a65f3e](https://github.com/koharu-rs/koharu/commit/1a65f3e7ab1263c795a342e5614014faafb6a4b3))
- *(navigator)* Say how many pages a selection covers ([#1096](https://github.com/koharu-rs/koharu/issues/1096)) - ([5ab47ee](https://github.com/koharu-rs/koharu/commit/5ab47ee738c9faa1e03f764bf93e850dcaa1149e))
- *(ui)* Show download state for local translation models ([#1039](https://github.com/koharu-rs/koharu/issues/1039)) - ([d8a68ba](https://github.com/koharu-rs/koharu/commit/d8a68ba2f380a18199a68bf40c6633f9db1ae7fb))
- Export a project as a CBZ archive ([#1095](https://github.com/koharu-rs/koharu/issues/1095)) - ([69e67f9](https://github.com/koharu-rs/koharu/commit/69e67f96337151b03890a774f4983acc207ff145))

### 🐛 Bug Fixes

- *(app)* Support ctrl and shift multi-select in the layer panel ([#1089](https://github.com/koharu-rs/koharu/issues/1089)) - ([eaa42f2](https://github.com/koharu-rs/koharu/commit/eaa42f240824796e3a0422ddd9c880c2cd2f2bd2))
- *(ui)* Long project names pushing the delete button off screen ([#1093](https://github.com/koharu-rs/koharu/issues/1093)) - ([0704f7f](https://github.com/koharu-rs/koharu/commit/0704f7f81ad7a992b62eab642a4b6706f782af77))


## [0.82.1](https://github.com/koharu-rs/koharu/compare/0.82.0..0.82.1) - 2026-09-11

### 🐛 Bug Fixes

- *(ci)* Pin AppImage helper source URL - ([a7431c5](https://github.com/koharu-rs/koharu/commit/a7431c5a5e7517cb7413309e4e4da5679efa20b1))

### ⚙️ Miscellaneous Tasks

- *(app)* Default the processing scope to the selection ([#1088](https://github.com/koharu-rs/koharu/issues/1088)) - ([767e4d0](https://github.com/koharu-rs/koharu/commit/767e4d0441f986c18e55fc4e1af42f3dddfd860e))


## [0.82.0](https://github.com/koharu-rs/koharu/compare/0.81.10..0.82.0) - 2026-09-11

### ⛰️  Features

- *(runtime)* Update native runtimes and CUDA 13.3 - ([67d507b](https://github.com/koharu-rs/koharu/commit/67d507b4cf3959208e87201f62b03ba771d3f372))

### ⚙️ Miscellaneous Tasks

- *(scripts)* Add Kindle JP downloader - ([8ccfe9f](https://github.com/koharu-rs/koharu/commit/8ccfe9ffafd8037e06c8999213dd55a78a6f7b37))


## [0.81.9](https://github.com/koharu-rs/koharu/compare/0.81.8..0.81.9) - 2026-09-08

### 🐛 Bug Fixes

- *(runtime)* Update Torch to v2.13.0.6 - ([7a6884a](https://github.com/koharu-rs/koharu/commit/7a6884a67b3c0a4b1f48f69eb59dd2230292b0c7))

### 🚜 Refactor

- *(runtime)* Simplify accelerator discovery - ([087b40a](https://github.com/koharu-rs/koharu/commit/087b40aabc9d26c1f0195916963f1980ac7d6f09))

### ⚙️ Miscellaneous Tasks

- Align contribution template wording with OSS conventions - ([edfbf84](https://github.com/koharu-rs/koharu/commit/edfbf8428d33e726ba8530c6b9ca9610015b62a5))
- Shorten issue template filenames - ([7f046cb](https://github.com/koharu-rs/koharu/commit/7f046cb7f59d9ff18103696f7d80ed5b34c8c9d3))
- Simplify contribution templates and use issue types - ([e29860a](https://github.com/koharu-rs/koharu/commit/e29860a75f551f1e0d5d4384eda8dc98aba97d73))


## [0.81.8](https://github.com/koharu-rs/koharu/compare/0.81.7..0.81.8) - 2026-09-08

### 🐛 Bug Fixes

- *(app)* Disable devtools to prevent F12 crash ([#1042](https://github.com/koharu-rs/koharu/issues/1042)) ([#1044](https://github.com/koharu-rs/koharu/issues/1044)) - ([fa9d907](https://github.com/koharu-rs/koharu/commit/fa9d90727c8187c965951e0c3762a548e5497250))
- *(runtime)* Skip unsupported Linux ROCm targets - ([e460a9b](https://github.com/koharu-rs/koharu/commit/e460a9bfd3b02ea2bbdb6701f956bb0df3cbd0b8))

### 📚 Documentation

- Align documentation with implementation - ([4f8216a](https://github.com/koharu-rs/koharu/commit/4f8216aec1e948c53aef6e63b0dcb7ff83142c2e))
- Migrate site to Mintlify ([#1049](https://github.com/koharu-rs/koharu/issues/1049)) - ([15ab5a6](https://github.com/koharu-rs/koharu/commit/15ab5a651916c9a0801ca612fda851cf74079866))

### ⚙️ Miscellaneous Tasks

- *(editor)* Change default brush color to pure white ([#1053](https://github.com/koharu-rs/koharu/issues/1053)) - ([6bdac20](https://github.com/koharu-rs/koharu/commit/6bdac20428388918564294cf8e8b98dcecf74c6c))
- Update feature request template name and label - ([fb1071a](https://github.com/koharu-rs/koharu/commit/fb1071a8e701128738de9b29b17d45034fd3dd54))


## [0.81.7](https://github.com/koharu-rs/koharu/compare/0.81.6..0.81.7) - 2026-09-05

### 🐛 Bug Fixes

- *(app)* Remove ineffective hide-chrome-bubbles flag - ([5e317b6](https://github.com/koharu-rs/koharu/commit/5e317b6255faf2802b5a7e3a58a2719f0e0a86c5))

### ⚙️ Miscellaneous Tasks

- Remove summary GHA - ([3a0c6a3](https://github.com/koharu-rs/koharu/commit/3a0c6a366d5355dee7a19cc905f28d84afa6e4b8))


## [0.81.6](https://github.com/koharu-rs/koharu/compare/0.81.5..0.81.6) - 2026-09-04

### 🐛 Bug Fixes

- *(app)* Pass Linux CEF switches correctly - ([24bda3a](https://github.com/koharu-rs/koharu/commit/24bda3a5cc9d47ed45b0d118cbf0711c3b46effe))


## [0.81.5](https://github.com/koharu-rs/koharu/compare/0.81.4..0.81.5) - 2026-09-03

### 🐛 Bug Fixes

- *(updater)* Install Windows updates quietly - ([e2df1f6](https://github.com/koharu-rs/koharu/commit/e2df1f60ad3850b79d78b224dc698de6c2d82c8b))


## [0.81.4](https://github.com/koharu-rs/koharu/compare/0.81.3..0.81.4) - 2026-09-03

### 🐛 Bug Fixes

- *(translator)* Recover model responses the JSON repair layer rejects ([#1022](https://github.com/koharu-rs/koharu/issues/1022)) - ([e6d330c](https://github.com/koharu-rs/koharu/commit/e6d330c83a76ed3efa1f7ab15988f81544df8219))


## [0.81.3](https://github.com/koharu-rs/koharu/compare/0.81.2..0.81.3) - 2026-09-03

### 🐛 Bug Fixes

- *(ci)* Remove AppImage bundle target ([#1035](https://github.com/koharu-rs/koharu/issues/1035)) ([#1037](https://github.com/koharu-rs/koharu/issues/1037)) - ([859ae68](https://github.com/koharu-rs/koharu/commit/859ae68a6c012afe349bedffc616e38a929b8f19))


## [0.81.2](https://github.com/koharu-rs/koharu/compare/0.81.1..0.81.2) - 2026-09-03

### 🐛 Bug Fixes

- *(agent)* Recover from invalidated Codex refresh tokens ([#1034](https://github.com/koharu-rs/koharu/issues/1034)) - ([5f299cd](https://github.com/koharu-rs/koharu/commit/5f299cd88e2ecfd834823a6e62068f420a72f73a))


## [0.81.1](https://github.com/koharu-rs/koharu/compare/0.81.0..0.81.1) - 2026-09-02

### ⚙️ Miscellaneous Tasks

- Build Linux ARM64 application - ([4add6d8](https://github.com/koharu-rs/koharu/commit/4add6d8d7a60f7a7cafc70a9b756fae4a3b0dd6a))


## [0.81.0](https://github.com/koharu-rs/koharu/compare/0.80.0..0.81.0) - 2026-09-02

### ⛰️  Features

- *(runtime)* Support Linux ARM64 CUDA - ([892db6b](https://github.com/koharu-rs/koharu/commit/892db6bfe0d4e1f461793341a26607bfddbba59a))
- *(runtime)* Support all ROCm 10 targets - ([1938566](https://github.com/koharu-rs/koharu/commit/193856650c85352eff530fbfbab75ef83e6679d9))

### 🐛 Bug Fixes

- *(runtime)* Align ROCm targets with llama.cpp - ([eadb797](https://github.com/koharu-rs/koharu/commit/eadb7976450ded81849d88b79e1d0f279da6c928))
- *(runtime)* Drop unsupported gfx1250 - ([64173ab](https://github.com/koharu-rs/koharu/commit/64173abbc4fd4c089bf5c3d8a9e350c483e4cbef))
- *(runtime)* Use exact ROCm library paths - ([eb06347](https://github.com/koharu-rs/koharu/commit/eb063470e06a8c8fdc2e510774996915c869fbba))

### 🚜 Refactor

- *(runtime)* Inline ROCm device library check - ([9152946](https://github.com/koharu-rs/koharu/commit/9152946a89e96fa2cc9ec78c7385d190afa0c014))

### 🧪 Testing

- *(runtime)* Remove gfx1250 reference - ([c3e79e6](https://github.com/koharu-rs/koharu/commit/c3e79e689179921c70de04cb5ac9913afb3ce8a5))

### ⚙️ Miscellaneous Tasks

- Update sponsors ([#943](https://github.com/koharu-rs/koharu/issues/943)) - ([687af18](https://github.com/koharu-rs/koharu/commit/687af180abcd5ecb69994d997acfcef115ad560f))


## [0.80.0](https://github.com/koharu-rs/koharu/compare/0.79.5..0.80.0) - 2026-08-31

### ⛰️  Features

- *(llama)* Sync utilityai wrapper changes - ([5b4b9b8](https://github.com/koharu-rs/koharu/commit/5b4b9b8e862e06b7a1e9e4d2bef383fe2b2f63c5))

### 📚 Documentation

- Improve contribution guidelines - ([971fed9](https://github.com/koharu-rs/koharu/commit/971fed9c16bf712d5bb1ddf9e46abaf67a018dfb))


## [0.79.5](https://github.com/koharu-rs/koharu/compare/0.79.4..0.79.5) - 2026-08-31

### 🐛 Bug Fixes

- *(ci)* Separate runner image caches - ([5ba1d97](https://github.com/koharu-rs/koharu/commit/5ba1d974ed81f8e40a3afc5d7673b52b5f650f72))
- *(ml)* Pass ggml Metal backend name MTL0 to FLUX.2 ([#1006](https://github.com/koharu-rs/koharu/issues/1006)) - ([01ba67a](https://github.com/koharu-rs/koharu/commit/01ba67a6e0686d2d39b456eeeab4e13a0e08b652))
- *(runtime)* Update native dependencies - ([1c736f7](https://github.com/koharu-rs/koharu/commit/1c736f70ffbc19cc23c37f92bbc99beb6d354f37))
- *(runtime)* Update ROCm to 10.0 - ([0147de1](https://github.com/koharu-rs/koharu/commit/0147de13c2f09375b2888a18f0ad84f4e34f600e))
- *(ui)* Select CJK glyph variants from the interface language ([#999](https://github.com/koharu-rs/koharu/issues/999)) - ([d22757d](https://github.com/koharu-rs/koharu/commit/d22757d0f8f7db85f0ef9ccb3306824b32eab919))

### 📚 Documentation

- Clarify hardware acceleration requirements - ([ba43b2d](https://github.com/koharu-rs/koharu/commit/ba43b2dc23687eecc8c141e2ffe8a13573386b38))

### ⚙️ Miscellaneous Tasks

- Use latest Windows runners - ([13d52c0](https://github.com/koharu-rs/koharu/commit/13d52c0a3e72ba05fb7aa7bd2f350afe43c3076c))

### Runtime

- Limit ROCm devices to official ROCm 10 - ([ccfdf34](https://github.com/koharu-rs/koharu/commit/ccfdf340c930601e814bdc790dbb017382ee1282))
- Support every ROCm 10 device target - ([f282f22](https://github.com/koharu-rs/koharu/commit/f282f22528218092d93a4453beb4619adc77c16c))


## [0.79.4](https://github.com/koharu-rs/koharu/compare/0.79.3..0.79.4) - 2026-08-28

### 🐛 Bug Fixes

- *(runtime)* Update Torch to v2.13.0.3 - ([fd0ca01](https://github.com/koharu-rs/koharu/commit/fd0ca01e0ceba2d198fde4b981da7efa8c0d32ed))
- *(runtime)* Update Torch release - ([2f308fa](https://github.com/koharu-rs/koharu/commit/2f308fa2729f6fd34155ada2a1686851e7f1213b))

### 📚 Documentation

- Update readme - ([4932a9d](https://github.com/koharu-rs/koharu/commit/4932a9d02a925b014f8d7f8e5768bf6932c2f134))


## [0.79.3](https://github.com/koharu-rs/koharu/compare/0.79.2..0.79.3) - 2026-08-27

### 🐛 Bug Fixes

- *(runtime)* Use dedicated release repositories - ([86ff7f0](https://github.com/koharu-rs/koharu/commit/86ff7f0f8a2fd23d6d0d0658751a31bf9604bdc3))

### ⚙️ Miscellaneous Tasks

- Update repository links - ([bf516a0](https://github.com/koharu-rs/koharu/commit/bf516a01f2c8a42d2c559410ef7070c67c81e227))
- Update codeowners - ([52dfe1e](https://github.com/koharu-rs/koharu/commit/52dfe1e6984c631ebae63cabec71a5e4f12310ac))


## [0.79.2](https://github.com/koharu-rs/koharu/compare/0.79.1..0.79.2) - 2026-08-27

### 🐛 Bug Fixes

- *(runtime)* Use koharu-rs release repositories - ([559aab7](https://github.com/koharu-rs/koharu/commit/559aab7b1328e31191ef1356fdc57103329bc3b4))


## [0.79.1](https://github.com/koharu-rs/koharu/compare/0.79.0..0.79.1) - 2026-08-27

### 🐛 Bug Fixes

- *(build)* Pin Tauri CEF toolchain - ([a9ce05f](https://github.com/koharu-rs/koharu/commit/a9ce05f83465382ebe866ed8943510b90b50cef6))


## [0.79.0](https://github.com/koharu-rs/koharu/compare/0.78.2..0.79.0) - 2026-08-26

### ⛰️  Features

- Add Hayai OCR model ([#988](https://github.com/koharu-rs/koharu/issues/988)) - ([156c5fc](https://github.com/koharu-rs/koharu/commit/156c5fcf6222030521fc5963e75d826c17c7e546))

### 🐛 Bug Fixes

- *(runtime)* Restore macOS Torch load order - ([10c440a](https://github.com/koharu-rs/koharu/commit/10c440aa960a714647094ad331f5f8c772fc56ee))
- Inpaint preview mask transparency ([#987](https://github.com/koharu-rs/koharu/issues/987)) - ([023bf7a](https://github.com/koharu-rs/koharu/commit/023bf7a6496dbf13344da9ddf39649987efb4609))


## [0.78.2](https://github.com/koharu-rs/koharu/compare/0.78.1..0.78.2) - 2026-08-26

### 🐛 Bug Fixes

- *(ci)* Extend native build timeout - ([19a7999](https://github.com/koharu-rs/koharu/commit/19a7999e3ba7a18b0036092990cbcff23ab4ec40))
- *(ci)* Use CodeBuild project defaults - ([bbb2f42](https://github.com/koharu-rs/koharu/commit/bbb2f421be6e11a4bc67a1c9743583aa07592c4b))
- *(ci)* Route CodeBuild jobs by platform - ([8a7472d](https://github.com/koharu-rs/koharu/commit/8a7472d4c920e51372543ec99185fe58183ab313))
- *(ci)* Apply explicit CodeBuild overrides - ([d47413c](https://github.com/koharu-rs/koharu/commit/d47413c0c99afeef5b88f5b75136f1edd0ea6070))
- *(ci)* Use CodeBuild large runners - ([b3730fa](https://github.com/koharu-rs/koharu/commit/b3730fa1b04be3d62de3279edcdbde9df8328ccd))
- *(ci)* Use CodeBuild Ubuntu 7 image - ([44f9053](https://github.com/koharu-rs/koharu/commit/44f905360851dc9aa2e364017f052be43ee827e7))
- *(ci)* Support PyTorch 2.13 Torch builds - ([12da3d9](https://github.com/koharu-rs/koharu/commit/12da3d947eeb8ebaaa3333582847263c07234535))
- *(ci)* Persist Torch ROCm architectures - ([c434b7f](https://github.com/koharu-rs/koharu/commit/c434b7fa06e1560f3d91a9ea5e28a93ef414e214))
- *(ci)* Repair Torch accelerator builds - ([16551b7](https://github.com/koharu-rs/koharu/commit/16551b7fba2d4578796003d2b1345014bb8270ca))
- *(ci)* Use Linux CUDA package names - ([4a840e1](https://github.com/koharu-rs/koharu/commit/4a840e179719234cc462f809da0c1f2252e76410))
- *(ci)* Enable long paths for Torch checkout - ([575b243](https://github.com/koharu-rs/koharu/commit/575b243b635ca2686bfda7ef4715256024d92068))
- *(ci)* Include prerelease llama.cpp releases - ([ea545e3](https://github.com/koharu-rs/koharu/commit/ea545e31dbf99e6f1972537b736cc2713aded890))
- *(linux)* Prevent CEF mallinfo overflow - ([67cffb8](https://github.com/koharu-rs/koharu/commit/67cffb8fc7826ab16bf6cd987c3b680fe70fe44c))
- *(ml)* Disable MIOpen on Windows gfx10 - ([8818911](https://github.com/koharu-rs/koharu/commit/8818911f79b3909e4919b0acf2da987364c558b2))
- *(ml)* Align RF-DETR inference with upstream - ([e09feb8](https://github.com/koharu-rs/koharu/commit/e09feb87b3c95896b95feb4ce78848f6be9108e0))
- *(torch)* Restore stream serialization - ([9f73d2c](https://github.com/koharu-rs/koharu/commit/9f73d2c003d873ec00e34d0ae600d308f20053ff))
- *(torch)* Disambiguate module handle in C++20 - ([ba313b4](https://github.com/koharu-rs/koharu/commit/ba313b476ad668bd3e57f45781d9b530159f7324))
- Disable MIOpen on Windows - ([874ed98](https://github.com/koharu-rs/koharu/commit/874ed98c07bc34ef43d5a99e7e7232fa0c39fd2e))
- Resolve clippy warnings - ([bcefc52](https://github.com/koharu-rs/koharu/commit/bcefc5219fc74c9d8b1ec9f4c4cd80d23c0273fe))

### 🚜 Refactor

- *(runtime)* Simplify Torch package variants - ([922f0f4](https://github.com/koharu-rs/koharu/commit/922f0f4840580b43b5c474272d54e926f62016de))
- *(runtime)* Use bundled native releases - ([b5cfaba](https://github.com/koharu-rs/koharu/commit/b5cfaba989a19e4b4f519205dbd8c02a9c1077b9))
- *(runtime)* Require pinned Hugging Face revisions - ([dbed34d](https://github.com/koharu-rs/koharu/commit/dbed34d8b5de8b6bbad39ae42852b1a13e06ba3f))
- Refactor ci - ([5fdf2e7](https://github.com/koharu-rs/koharu/commit/5fdf2e74c0955dafc541cd385d3a4cd70980316d))

### 📚 Documentation

- Update screenshot - ([d66ffb9](https://github.com/koharu-rs/koharu/commit/d66ffb9edb4efd734a3bd0a08644d560ad2a513f))

### 🧪 Testing

- *(torch)* Remove runtime-dependent serialization tests - ([38fc352](https://github.com/koharu-rs/koharu/commit/38fc352fd01697dd2d938575e577b812bd18116b))
- *(torch)* Align serialization tests with upstream - ([bf93005](https://github.com/koharu-rs/koharu/commit/bf930058dbd3f160c610979e66fabae20faaaf5a))

### ⚙️ Miscellaneous Tasks

- *(runtime)* Restore GitHub-hosted runners - ([c1870af](https://github.com/koharu-rs/koharu/commit/c1870af0505411fb68a2513a852a232217456ff7))
- *(runtime)* Use CodeBuild runners - ([db2539f](https://github.com/koharu-rs/koharu/commit/db2539f03efa1272c6e4d2cedefbfe5c6199158b))
- *(runtime)* Update llama.cpp - ([d3ce865](https://github.com/koharu-rs/koharu/commit/d3ce865b39203be67a5ed7163d54f2c8fa0367a8))
- *(torch)* Use CodeBuild runners - ([88565ea](https://github.com/koharu-rs/koharu/commit/88565ea2f7a2076abaa870941d3df685dc4ed9db))
- Move runtime builds to dedicated repositories - ([a81c582](https://github.com/koharu-rs/koharu/commit/a81c5829ea99a45e04580ff97fd6affa81b2db34))
- Rename workflows - ([904546a](https://github.com/koharu-rs/koharu/commit/904546a5cc00c84e8bf17de6c3337e652ad8acd0))
- Use gha cache - ([36e21c3](https://github.com/koharu-rs/koharu/commit/36e21c3f394959703e29d743b8e60bfe44ea95a8))
- Stream compiler cache to GitHub Actions - ([ddac1e4](https://github.com/koharu-rs/koharu/commit/ddac1e469bdd9de570a64b12bd35090ac2993f00))
- Simplify Torch release packaging - ([eb2a66a](https://github.com/koharu-rs/koharu/commit/eb2a66aa31f4186a1eb028d19ed72438286a1100))
- Optimize native runtimes and package Torch shim - ([93cc5f6](https://github.com/koharu-rs/koharu/commit/93cc5f66dbd4bd0a0345552f45030e1d2c00b9d9))
- Build Torch runtime releases - ([c7daa73](https://github.com/koharu-rs/koharu/commit/c7daa7322fcba56e89803698129d40d327452679))


## [0.78.1](https://github.com/koharu-rs/koharu/compare/0.78.0..0.78.1) - 2026-08-22

### 🐛 Bug Fixes

- *(ml)* Disambiguate image buffer access - ([e4c976b](https://github.com/koharu-rs/koharu/commit/e4c976b96ec7c33089ea1a9dcc1f5184c53ab574))

### 🚜 Refactor

- *(runtime)* Simplify downloads - ([7834852](https://github.com/koharu-rs/koharu/commit/7834852e9258a43af626cbc2d626c46b69446ce2))


## [0.78.0](https://github.com/koharu-rs/koharu/compare/0.77.5..0.78.0) - 2026-08-22

### ⛰️  Features

- *(translator)* Add uncensored Qwen 3.8 model - ([e4c3d06](https://github.com/koharu-rs/koharu/commit/e4c3d069f3c9221575ed20e28a6e4693b39dec2a))

### 🐛 Bug Fixes

- *(runtime)* Improve accelerator detection - ([e7f0cbc](https://github.com/koharu-rs/koharu/commit/e7f0cbced69e7d621b06f32286d4105b70979409))


## [0.77.5](https://github.com/koharu-rs/koharu/compare/0.77.4..0.77.5) - 2026-08-21

### 🐛 Bug Fixes

- *(metrics)* Exclude telemetry from logs - ([299e883](https://github.com/koharu-rs/koharu/commit/299e883538402a092364457b7a383f0b209b79de))
- *(runtime)* Isolate system HIP discovery - ([c1fce14](https://github.com/koharu-rs/koharu/commit/c1fce14c4f914b309fdc0acef29f3ecee45e69ea))
- *(runtime)* Reject unsupported CUDA architectures - ([dc2c044](https://github.com/koharu-rs/koharu/commit/dc2c0442cc7d768e7b1ef37a75c463081d75f0c8))
- *(translator)* Map Gemini thinking controls - ([f53631b](https://github.com/koharu-rs/koharu/commit/f53631b402f6a7fc981638f00176f1d5517796b5))
- *(ui)* Preserve quick settings across navigation - ([5b38393](https://github.com/koharu-rs/koharu/commit/5b38393633be7b7cafbdf20de49c839c48632769))

### 🚜 Refactor

- Refine metrics - ([5f87445](https://github.com/koharu-rs/koharu/commit/5f87445e8739c17c627d403060d61bf58ba1067a))

### ⚙️ Miscellaneous Tasks

- Remove unused params - ([c7d635c](https://github.com/koharu-rs/koharu/commit/c7d635c59f5608088eb28e41a7c23e1ced15854c))
- Fix lint - ([68be117](https://github.com/koharu-rs/koharu/commit/68be11737b14e573928639e8e547612f08340428))


## [0.77.4](https://github.com/koharu-rs/koharu/compare/0.77.3..0.77.4) - 2026-08-20

### 📚 Documentation

- Describe agent resources - ([dff193d](https://github.com/koharu-rs/koharu/commit/dff193de9fdbd6e40b3ec9995358b40572cb8164))
- Make contribution guidance more welcoming - ([765d327](https://github.com/koharu-rs/koharu/commit/765d327170ae8330a54ef4755465467f956cef70))

### ⚙️ Miscellaneous Tasks

- *(runtime)* Update native runtimes - ([6df4ded](https://github.com/koharu-rs/koharu/commit/6df4ded508658019e3b969ac9dc863d8fdccc9e1))


## [0.77.3](https://github.com/koharu-rs/koharu/compare/0.77.2..0.77.3) - 2026-08-19

### 🐛 Bug Fixes

- *(translator)* Decode optional Gemini thinking capability - ([3da3391](https://github.com/koharu-rs/koharu/commit/3da339141b56b97323e001ce79df260cfd2ddc27))


## [0.77.2](https://github.com/koharu-rs/koharu/compare/0.77.1..0.77.2) - 2026-08-19

### 🐛 Bug Fixes

- *(runtime)* Load ROCm libraries globally - ([1dda084](https://github.com/koharu-rs/koharu/commit/1dda08440a0b6d2115025ee9a8def543375083ff))


## [0.77.1](https://github.com/koharu-rs/koharu/compare/0.77.0..0.77.1) - 2026-08-19

### 🐛 Bug Fixes

- *(runtime)* Load Linux cuFile for Torch - ([556485b](https://github.com/koharu-rs/koharu/commit/556485b18651e952e9adee92825b5c02d66ed31d))


## [0.77.0](https://github.com/koharu-rs/koharu/compare/0.76.0..0.77.0) - 2026-08-19

### ⛰️  Features

- Add native usage metrics - ([66e603d](https://github.com/koharu-rs/koharu/commit/66e603d4438a2f61aee41cf6bbe38c36e97f8219))

### 🐛 Bug Fixes

- *(ci)* Cover supported ROCm targets in HIP builds - ([b855982](https://github.com/koharu-rs/koharu/commit/b855982c3e2eba09b3fc285535828d972b11e77e))
- *(ci)* Target dependency releases at default branch - ([d2b04ad](https://github.com/koharu-rs/koharu/commit/d2b04ad4337229bcab4355610f936ef09bfc1417))
- *(pipeline)* Refine detection and inpainting reruns - ([acb7d99](https://github.com/koharu-rs/koharu/commit/acb7d99c9855db8c09224655c84d5d68e359c2e5))


## [0.76.0](https://github.com/koharu-rs/koharu/compare/0.75.16..0.76.0) - 2026-08-19

### ⛰️  Features

- *(translator)* Support local reasoning - ([87104fc](https://github.com/koharu-rs/koharu/commit/87104fcf4d419e0de0f9d0cca7c404d87a0b6a14))

### 🐛 Bug Fixes

- *(translator)* Respect model capabilities - ([f842172](https://github.com/koharu-rs/koharu/commit/f842172e636628da0a018dfa1c4811d4d90f5301))
- *(translator)* Align reasoning capabilities - ([5b6672c](https://github.com/koharu-rs/koharu/commit/5b6672ccefb94a1afefcaf45190cb633b5b65442))


## [0.75.16](https://github.com/koharu-rs/koharu/compare/0.75.15..0.75.16) - 2026-08-19

### 🐛 Bug Fixes

- *(ci)* Restore Windows 2022 app builds - ([bf7a6ea](https://github.com/koharu-rs/koharu/commit/bf7a6ea9036e7eb422bc298d13e9e1e181ba190a))
- *(ci)* Stabilize dependency builds - ([2486494](https://github.com/koharu-rs/koharu/commit/248649469d15213ef2d64146a8bd8320ebf7edd2))
- *(editor)* Replace text centered stroke with outward path ([#951](https://github.com/koharu-rs/koharu/issues/951)) - ([fbc2e4f](https://github.com/koharu-rs/koharu/commit/fbc2e4f11b6f0f7a815b00590a6bcaae574b2008))

### ⚙️ Miscellaneous Tasks

- Use ubuntu-latest runners - ([dda25ba](https://github.com/koharu-rs/koharu/commit/dda25baa1f70722c87de10ecc5216a0e742331a7))
- Use windows-latest runners - ([d4997ca](https://github.com/koharu-rs/koharu/commit/d4997cad5dd1855f4b11e63ff250ba852e09864e))


## [0.75.15](https://github.com/koharu-rs/koharu/compare/0.75.14..0.75.15) - 2026-08-19

### 🐛 Bug Fixes

- *(ci)* Avoid MSVC environment during app builds - ([7ab39f1](https://github.com/koharu-rs/koharu/commit/7ab39f14676ef0ff39166cfa1cc70a334af7dbbb))

### ⚙️ Miscellaneous Tasks

- Enable Linux AppImage bundling - ([6d4d303](https://github.com/koharu-rs/koharu/commit/6d4d303ea0cacbfba3ffa70280e2f915cda15ac6))


## [0.75.14](https://github.com/koharu-rs/koharu/compare/0.75.13..0.75.14) - 2026-08-19

### 🐛 Bug Fixes

- *(runtime)* Preserve ROCm wheel layout - ([b830b49](https://github.com/koharu-rs/koharu/commit/b830b4955cd7411070a5526dea53caf0754c9578))

### ⚙️ Miscellaneous Tasks

- Optimize release caches - ([9aba741](https://github.com/koharu-rs/koharu/commit/9aba7419dbc9358bb77951995b691cfffd24f49c))


## [0.75.13](https://github.com/koharu-rs/koharu/compare/0.75.12..0.75.13) - 2026-08-19

### 🐛 Bug Fixes

- *(runtime)* Share ROCm runtime on Linux - ([c6dab0c](https://github.com/koharu-rs/koharu/commit/c6dab0c076129551627744ac491b77f3bde4d66d))


## [0.75.12](https://github.com/koharu-rs/koharu/compare/0.75.11..0.75.12) - 2026-08-19

### 🐛 Bug Fixes

- *(ui)* Gate vision by model capability - ([80b03f1](https://github.com/koharu-rs/koharu/commit/80b03f16d7340fd0560720f18806f31425f44216))


## [0.75.11](https://github.com/koharu-rs/koharu/compare/0.75.10..0.75.11) - 2026-08-18

### 🐛 Bug Fixes

- *(runtime)* Isolate bundled ROCm libraries on Linux - ([6c21c9a](https://github.com/koharu-rs/koharu/commit/6c21c9add22e97ef75c7aa6459eb1c1c76ef1614))

### ⚙️ Miscellaneous Tasks

- Disable OpenMP for stable-diffusion.cpp - ([77de3a4](https://github.com/koharu-rs/koharu/commit/77de3a4d4d9f28fe290344e83c7cc3f9330bd313))


## [0.75.10](https://github.com/koharu-rs/koharu/compare/0.75.9..0.75.10) - 2026-08-18

### 🐛 Bug Fixes

- *(runtime)* Load CUDA Torch dependencies in order - ([0d20664](https://github.com/koharu-rs/koharu/commit/0d2066409ed827761fbe5fc782cded94d13825b1))


## [0.75.9](https://github.com/koharu-rs/koharu/compare/0.75.8..0.75.9) - 2026-08-18

### 🐛 Bug Fixes

- *(translator)* Use LM Studio vision capability - ([8ab7cde](https://github.com/koharu-rs/koharu/commit/8ab7cde12bfc8fc9bae2012c531a8442cd13426a))


## [0.75.8](https://github.com/koharu-rs/koharu/compare/0.75.7..0.75.8) - 2026-08-18

### 🐛 Bug Fixes

- *(runtime)* Isolate bundled DRM symbols on Linux - ([fb74b75](https://github.com/koharu-rs/koharu/commit/fb74b7527bf1ddc3bd832cde09f3e2cc01f3c319))

### ⚙️ Miscellaneous Tasks

- Cache on release - ([9772b7c](https://github.com/koharu-rs/koharu/commit/9772b7cde02f5fd3896834d41a0a218243971e46))


## [0.75.7](https://github.com/koharu-rs/koharu/compare/0.75.6..0.75.7) - 2026-08-18

### 🐛 Bug Fixes

- *(app)* Limit persistent log size - ([a4e8b4d](https://github.com/koharu-rs/koharu/commit/a4e8b4d029f2304eabbdc4a00059d67ee9cbd261))


## [0.75.6](https://github.com/koharu-rs/koharu/compare/0.75.5..0.75.6) - 2026-08-18

### 🐛 Bug Fixes

- *(ml)* Select precision by device capability - ([ce2e6fb](https://github.com/koharu-rs/koharu/commit/ce2e6fbe2a4a31f7355c5c892ee9c5f4a6083e54))
- *(runtime)* Retry interrupted download ranges - ([1143fe7](https://github.com/koharu-rs/koharu/commit/1143fe77dd1179e4e477c1776aff8d5f62382dbb))
- *(runtime)* Correct Linux cuDNN library manifest - ([84ef3ee](https://github.com/koharu-rs/koharu/commit/84ef3ee5ed6c40e6ba0a2e9f0b2e92d25c761969))


## [0.75.5](https://github.com/koharu-rs/koharu/compare/0.75.4..0.75.5) - 2026-08-18

### ⛰️  Features

- *(app)* Persist backend logs - ([3587243](https://github.com/koharu-rs/koharu/commit/3587243199c39335755ca28669dd171f412d8b6f))


## [0.75.4](https://github.com/koharu-rs/koharu/compare/0.75.3..0.75.4) - 2026-08-18

### 🐛 Bug Fixes

- *(runtime)* Load ROCm Torch dependencies in order - ([01bc970](https://github.com/koharu-rs/koharu/commit/01bc97057d89169a5251dec9236707bb087f25b8))


## [0.75.3](https://github.com/koharu-rs/koharu/compare/0.75.2..0.75.3) - 2026-08-18

### 🐛 Bug Fixes

- *(ui)* Preserve model toggle preferences - ([63764d6](https://github.com/koharu-rs/koharu/commit/63764d6c28647cd992200474be164fc5faad6d47))


## [0.75.2](https://github.com/koharu-rs/koharu/compare/0.75.1..0.75.2) - 2026-08-18

### 🐛 Bug Fixes

- *(app)* Restore frameless window resizing - ([d8bddc4](https://github.com/koharu-rs/koharu/commit/d8bddc426b48758c8feec39694438c8699956d26))


## [0.75.1](https://github.com/koharu-rs/koharu/compare/0.75.0..0.75.1) - 2026-08-18

### ⚡ Performance

- *(runtime)* Accelerate multipart downloads - ([22dab37](https://github.com/koharu-rs/koharu/commit/22dab373485245bbe1ce9ec2b35ca7a72ba56d45))


## [0.75.0](https://github.com/koharu-rs/koharu/compare/0.74.0..0.75.0) - 2026-08-18

### ⛰️  Features

- *(runtime)* Add Linux CUDA and ROCm artifacts - ([cf914e8](https://github.com/koharu-rs/koharu/commit/cf914e8b92aee5829e6a6a03edd08a893b0eda95))

### 🐛 Bug Fixes

- *(ci)* Use Linux CUDA package names - ([2a05c67](https://github.com/koharu-rs/koharu/commit/2a05c67c24736c7bc117961c27c954ca5676276f))

### 📚 Documentation

- Improve readme feature list - ([b015225](https://github.com/koharu-rs/koharu/commit/b0152251435d6fff9afe3c746a76014e1150169c))
- Improve readme - ([316795b](https://github.com/koharu-rs/koharu/commit/316795b93fe66f1abfea07af30cd98924b456a5d))
- Document hardware runtime support - ([2d38f14](https://github.com/koharu-rs/koharu/commit/2d38f14ef4c76ad00355f7fe3ccb2004f7525c05))
- Expand debug logging guide - ([cba2629](https://github.com/koharu-rs/koharu/commit/cba26293a26b9777a29769099c636e41d30f6454))

### ⚡ Performance

- *(runtime)* Maximize download throughput - ([b608a9f](https://github.com/koharu-rs/koharu/commit/b608a9f7f7311969fd7c5a31c0d1eb81c153c03b))

### ⚙️ Miscellaneous Tasks

- Automate native dependency releases - ([9cd3100](https://github.com/koharu-rs/koharu/commit/9cd3100515c17fbb0007bc456c5e47add6a49a55))


## [0.74.0](https://github.com/koharu-rs/koharu/compare/0.73.0..0.74.0) - 2026-08-18

### ⛰️  Features

- *(runtime)* Support ROCm Torch on Linux - ([7462036](https://github.com/koharu-rs/koharu/commit/7462036cbda998e4517b3925d3117d8f36549f3f))

### 🐛 Bug Fixes

- *(app)* Hide link status bubble - ([002ec11](https://github.com/koharu-rs/koharu/commit/002ec11bd6133c082cf5989ac57ddb4f0f2ef46a))


## [0.73.0](https://github.com/koharu-rs/koharu/compare/0.72.0..0.73.0) - 2026-08-17

### ⛰️  Features

- *(ocr)* Tighten PaddleOCR-VL sampling - ([653eb14](https://github.com/koharu-rs/koharu/commit/653eb14b02d23693a036a5e9f5391a97b572f9c1))
- *(translator)* Tune local model sampling - ([9962e14](https://github.com/koharu-rs/koharu/commit/9962e14c1a4ac77bfc102eb97275bdde37fc30f8))
- *(translator)* Strengthen translation prompt - ([efb28e3](https://github.com/koharu-rs/koharu/commit/efb28e3054344035ca1cf35e1d439b1a0b3f0160))
- Sort projects by recent activity - ([43d6930](https://github.com/koharu-rs/koharu/commit/43d69300482422ae5835baaf9bcf83a9e8b14c8a))
- Sort projects by recent use - ([369de57](https://github.com/koharu-rs/koharu/commit/369de5704aa8d7882f4d7dc1e0a60153ec6b5045))

### 🐛 Bug Fixes

- Refine provider and translation settings - ([138b2ff](https://github.com/koharu-rs/koharu/commit/138b2ff68ddc7af087845547fbd11a030799cb45))
- Improve provider credential controls - ([a09f25d](https://github.com/koharu-rs/koharu/commit/a09f25d382628b3c7f5343c87e02acf8cb5bf7e0))

### ⚡ Performance

- *(translator)* Optimize structured inference - ([e47620c](https://github.com/koharu-rs/koharu/commit/e47620c06479b6d3e422687dc048289fed8b1abf))


## [0.72.0](https://github.com/koharu-rs/koharu/compare/0.71.0..0.72.0) - 2026-08-17

### ⛰️  Features

- *(translator)* Discover provider model catalogs - ([412822d](https://github.com/koharu-rs/koharu/commit/412822d2c9d542fa39b963ad8e0d1f0a2820c7a4))
- *(translator)* Add Grok and MiniMax providers - ([800e32b](https://github.com/koharu-rs/koharu/commit/800e32bb4902d48919313b6ba4ebe05247b7e07a))
- *(translator)* Refresh remote model catalogs - ([08601a8](https://github.com/koharu-rs/koharu/commit/08601a8fbffbc7cb802e791d50483635d12f51e2))


## [0.71.0](https://github.com/koharu-rs/koharu/compare/0.70.6..0.71.0) - 2026-08-17

### ⛰️  Features

- Support archive and PDF page imports - ([79cc4d6](https://github.com/koharu-rs/koharu/commit/79cc4d6cf62ee96a071a1ea6d86b834a879755ce))

### 🐛 Bug Fixes

- *(renderer)* Apply language-aware line breaking - ([d4c075f](https://github.com/koharu-rs/koharu/commit/d4c075fe95bcf511e91a4a15eff6a1f433658dc5))


## [0.70.6](https://github.com/koharu-rs/koharu/compare/0.70.5..0.70.6) - 2026-08-17

### 🐛 Bug Fixes

- Restore app icons - ([faf9f42](https://github.com/koharu-rs/koharu/commit/faf9f42d83212dda2d1c65743c46d167658bf64a))


## [0.70.5](https://github.com/koharu-rs/koharu/compare/0.70.4..0.70.5) - 2026-08-17

### 🐛 Bug Fixes

- *(macos)* Titlebar style - ([19ec24e](https://github.com/koharu-rs/koharu/commit/19ec24ee76764f1c2b4e6e8433f4a8fbb6bc0eb7))

### ⚙️ Miscellaneous Tasks

- *(dev)* Fix macos development - ([2169d0d](https://github.com/koharu-rs/koharu/commit/2169d0d298e4f40003f9379990945a3049e68f2c))


## [0.70.4](https://github.com/koharu-rs/koharu/compare/0.70.3..0.70.4) - 2026-08-16


## [0.70.3](https://github.com/koharu-rs/koharu/compare/0.70.2..0.70.3) - 2026-08-16

### 🐛 Bug Fixes

- *(runtime)* Disable broken gfx1032 inpainting solver - ([8199a8b](https://github.com/koharu-rs/koharu/commit/8199a8b20e5cbfb4affba569475d66bda0eb4572))


## [0.70.2](https://github.com/koharu-rs/koharu/compare/0.70.1..0.70.2) - 2026-08-16

### 🐛 Bug Fixes

- *(runtime)* Disable broken gfx1032 Winograd solver - ([4d9f3ac](https://github.com/koharu-rs/koharu/commit/4d9f3acad1232ab6ba6c3832ab1e99848c5270d2))


## [0.70.1](https://github.com/koharu-rs/koharu/compare/0.70.0..0.70.1) - 2026-08-16

### 🐛 Bug Fixes

- *(editor)* Preserve automatic text direction - ([cd57c82](https://github.com/koharu-rs/koharu/commit/cd57c827ad0375744b7160f65044bd661d0bde5c))
- *(ui)* Avoid localized hydration mismatch - ([c108afb](https://github.com/koharu-rs/koharu/commit/c108afb119d3ddb68f9bc2e9a71ab0619853a48f))


## [0.70.0](https://github.com/koharu-rs/koharu/compare/0.69.1..0.70.0) - 2026-08-16

### ⛰️  Features

- *(translator)* Enforce keyed translation output - ([6269da2](https://github.com/koharu-rs/koharu/commit/6269da2c4f1d259e28abc9bb72fc76c9a299a49f))

### 🐛 Bug Fixes

- *(renderer)* Respect text direction defaults - ([098d697](https://github.com/koharu-rs/koharu/commit/098d697f982fb66300eb7ff900085d29270f5afa))
- Configure CEF remote debugging in debug builds - ([eaee34e](https://github.com/koharu-rs/koharu/commit/eaee34e3ad39732a93ea8550a3a3503d91ef9a99))

### 📚 Documentation

- Update development prerequisites - ([fc183d8](https://github.com/koharu-rs/koharu/commit/fc183d89546eaa670416c3010271d79b28442dff))


## [0.69.1](https://github.com/koharu-rs/koharu/compare/0.69.0..0.69.1) - 2026-08-16

### 🐛 Bug Fixes

- Compress PNG exports - ([c3d06fb](https://github.com/koharu-rs/koharu/commit/c3d06fbd65c2d7ff47120f8c9c4a00a996b87290))
- Preserve canvas zoom and vertical text - ([28968b4](https://github.com/koharu-rs/koharu/commit/28968b4414e23e7d882f69642ba1efdcdeb0f443))
- Brush freeze bug, Change brush size with alt + scroll wheel ([#937](https://github.com/koharu-rs/koharu/issues/937)) - ([0ebc038](https://github.com/koharu-rs/koharu/commit/0ebc038442c6cb92dd8943e06f632837f9b19863))


## [0.69.0](https://github.com/koharu-rs/koharu/compare/0.68.0..0.69.0) - 2026-08-15

### ⛰️  Features

- *(translator)* Add Qwen 3.8 27B model - ([c17d7a0](https://github.com/koharu-rs/koharu/commit/c17d7a075c866f30eba1464975f5b34ae4ca5141))

### 🐛 Bug Fixes

- *(ui)* Align updater header content - ([d80649d](https://github.com/koharu-rs/koharu/commit/d80649d0a803b2b06db2d966b631d8a4d4f6e383))


## [0.68.0](https://github.com/koharu-rs/koharu/compare/0.67.3..0.68.0) - 2026-08-15

### ⛰️  Features

- *(i18n)* Detect preferred language - ([a6defc2](https://github.com/koharu-rs/koharu/commit/a6defc2cb98c2a145a4f6ed7ae8e3b593c8f5c68))

### 🐛 Bug Fixes

- *(ui)* Keep translation controls usable while saving - ([a0df79a](https://github.com/koharu-rs/koharu/commit/a0df79a1b04a2d416bfb46ebe30d95db78246cc7))


## [0.67.3](https://github.com/koharu-rs/koharu/compare/0.67.2..0.67.3) - 2026-08-15

### 🐛 Bug Fixes

- *(desktop)* Enable Linux WebGPU Vulkan - ([6e19d68](https://github.com/koharu-rs/koharu/commit/6e19d6877feb17973f5b78d489ae633925b846f9))


## [0.67.2](https://github.com/koharu-rs/koharu/compare/0.67.1..0.67.2) - 2026-08-15

### 🚜 Refactor

- Use Tauri with CEF - ([a6c71bd](https://github.com/koharu-rs/koharu/commit/a6c71bd06673bbc428cb878987fa135968dc879f))


## [0.67.1](https://github.com/koharu-rs/koharu/compare/0.67.0..0.67.1) - 2026-08-15

### 🐛 Bug Fixes

- *(ui)* Preserve output picker state while saving - ([7fe1d29](https://github.com/koharu-rs/koharu/commit/7fe1d29d77c5c0308bba28f4eac1fb89dc544431))

### ⚙️ Miscellaneous Tasks

- Enable devtools - ([49883fc](https://github.com/koharu-rs/koharu/commit/49883fce9bbbf9d25ea830abb738bd4375fc5fd5))


## [0.67.0](https://github.com/koharu-rs/koharu/compare/0.66.10..0.67.0) - 2026-08-15

### ⛰️  Features

- Update diffusion and ggml FFI bindings - ([6959411](https://github.com/koharu-rs/koharu/commit/6959411c7ccabab694683bb95d155f92ef90ccd6))

### 🐛 Bug Fixes

- Correct updater dialog presentation - ([6a9a3d8](https://github.com/koharu-rs/koharu/commit/6a9a3d8f9ebc35a17e4250910379154f85d07724))
- Disable viewport scaling - ([4cfebec](https://github.com/koharu-rs/koharu/commit/4cfebec4bf76400575b1d7a8fe26a1a7eac4858b))

### 🚜 Refactor

- WebGPU/WASM-based canvas - ([6ebec47](https://github.com/koharu-rs/koharu/commit/6ebec470c29200e2120309ce92b59f460b8037cc))
- Restructure application components - ([b87b93b](https://github.com/koharu-rs/koharu/commit/b87b93b28886d9e4ab71980edf0eea0c8eca3741))

### 🧪 Testing

- *(koharu)* Mock canvas WASM module in Vitest - ([1d35a33](https://github.com/koharu-rs/koharu/commit/1d35a33522a1c722100c4a0331596352ac94b47e))

### ⚙️ Miscellaneous Tasks

- Update sponsors ([#927](https://github.com/koharu-rs/koharu/issues/927)) - ([106a99c](https://github.com/koharu-rs/koharu/commit/106a99cccc656168742b53f304c6abbd4cf28cf9))
- Bump llama.cpp and sd.cpp - ([c4fddad](https://github.com/koharu-rs/koharu/commit/c4fddad24c77e345353788fae5c795bc329108bc))
- Remove unused workspace dependencies - ([cac8f75](https://github.com/koharu-rs/koharu/commit/cac8f75718ad2585bd449c9e85d725deba777529))


## [0.66.10](https://github.com/koharu-rs/koharu/compare/0.66.9..0.66.10) - 2026-08-14

### 🐛 Bug Fixes

- *(desktop)* Restore macOS keyboard input - ([2f178c1](https://github.com/koharu-rs/koharu/commit/2f178c1a9f3964f583ef1ce000e538dc62f9dde0))
- *(renderer)* Support tiled large images and mask geometry - ([7ac6e09](https://github.com/koharu-rs/koharu/commit/7ac6e0912b406a22885bac503b53e3f44efb632d))
- *(windows)* Attach to the parent console on startup - ([a8f649f](https://github.com/koharu-rs/koharu/commit/a8f649f7977db6d60fe1df5e177f2be6f823c554))
- Recover from an out-of-range detection threshold ([#912](https://github.com/koharu-rs/koharu/issues/912)) - ([dceb848](https://github.com/koharu-rs/koharu/commit/dceb8485471a8acaaa564e0160b599cc35de8de3))


## [0.66.9](https://github.com/koharu-rs/koharu/compare/0.66.8..0.66.9) - 2026-08-13

### 🐛 Bug Fixes

- Render IME preedit without yellow background - ([e81c0a1](https://github.com/koharu-rs/koharu/commit/e81c0a16210152b711d1e33aa6545e3876a183ce))


## [0.66.8](https://github.com/koharu-rs/koharu/compare/0.66.7..0.66.8) - 2026-08-13

### 🐛 Bug Fixes

- IME on CEF window - ([7a0b96b](https://github.com/koharu-rs/koharu/commit/7a0b96bdf9a7ae98c91b132777d026e797143eaf))
- Libkoharu-torch.so path - ([1626c7f](https://github.com/koharu-rs/koharu/commit/1626c7f64ba83d0d7f6d57916a6ffb2b2c0d1429))


## [0.66.7](https://github.com/koharu-rs/koharu/compare/0.66.6..0.66.7) - 2026-08-13

### 🐛 Bug Fixes

- Relax revision validation - ([f5467d4](https://github.com/koharu-rs/koharu/commit/f5467d4ae4a2eebc9a80cc55ed283f46a9d7410d))
- Only configure store path for windows - ([f228507](https://github.com/koharu-rs/koharu/commit/f22850771edb9e7544d59678e6b985892e8b84ee))


## [0.66.6](https://github.com/koharu-rs/koharu/compare/0.66.5..0.66.6) - 2026-08-13

### 🐛 Bug Fixes

- Run CEF subprocesses before Tokio - ([b608c14](https://github.com/koharu-rs/koharu/commit/b608c14437f290b779028a8003ee38a9c8697198))

### ⚙️ Miscellaneous Tasks

- Prefer rust cache - ([93b3f50](https://github.com/koharu-rs/koharu/commit/93b3f50eafb497c0908e902ebd9eb6cb290cd89c))


## [0.66.5](https://github.com/koharu-rs/koharu/compare/0.66.4..0.66.5) - 2026-08-13

### 🐛 Bug Fixes

- Runtime discover - ([c6f2271](https://github.com/koharu-rs/koharu/commit/c6f2271b26d995e5c3b671c34f33201eaee88a1c))

### 🚜 Refactor

- Remove usage-based eviction - ([47dd0d2](https://github.com/koharu-rs/koharu/commit/47dd0d29ac44e30d17fbc3d98caef05da612207b))


## [0.66.4](https://github.com/koharu-rs/koharu/compare/0.66.3..0.66.4) - 2026-08-13

### 🐛 Bug Fixes

- Missing ROCm files - ([ff37a02](https://github.com/koharu-rs/koharu/commit/ff37a02002b3480d9f74630f393f464313fe97c1))


## [0.66.3](https://github.com/koharu-rs/koharu/compare/0.66.2..0.66.3) - 2026-08-13

### 🐛 Bug Fixes

- Put store in resource dir - ([9590631](https://github.com/koharu-rs/koharu/commit/959063121cf15330d41c8acd03f2ffab60a6a2ed))


## [0.66.2](https://github.com/koharu-rs/koharu/compare/0.66.1..0.66.2) - 2026-08-13

### 🐛 Bug Fixes

- Bundle CEF correctly - ([10d2ae8](https://github.com/koharu-rs/koharu/commit/10d2ae8fd88fa32bd9818471e03f902b000e9989))


## [0.66.1](https://github.com/koharu-rs/koharu/compare/0.66.0..0.66.1) - 2026-08-13

### 🐛 Bug Fixes

- Update dialog overflow - ([66ce7c6](https://github.com/koharu-rs/koharu/commit/66ce7c635ef4d8fbcfbe445c7fc929746063fa3a))

### ⚙️ Miscellaneous Tasks

- Update sponsors ([#903](https://github.com/koharu-rs/koharu/issues/903)) - ([fe8075e](https://github.com/koharu-rs/koharu/commit/fe8075e9b67e9dca7275758149173a8b25f0e640))


## [0.66.0](https://github.com/koharu-rs/koharu/compare/0.65.3..0.66.0) - 2026-08-13

### ⛰️  Features

- CEF OSR - ([9379006](https://github.com/koharu-rs/koharu/commit/937900683eea385a89e0e6e7fc0065cc757e1fa2))
- Use CEF runtime - ([547106f](https://github.com/koharu-rs/koharu/commit/547106f17e8183046fb22572b532f6755eef02f7))


## [0.65.3](https://github.com/koharu-rs/koharu/compare/0.65.2..0.65.3) - 2026-08-13

### 🐛 Bug Fixes

- Restore Windows packaged app startup and icon - ([99dd895](https://github.com/koharu-rs/koharu/commit/99dd895aee94c18919062b215c48c132efe3de93))


## [0.65.2](https://github.com/koharu-rs/koharu/compare/0.65.1..0.65.2) - 2026-08-12


## [0.65.1](https://github.com/koharu-rs/koharu/compare/0.65.0..0.65.1) - 2026-08-12


## [0.65.0](https://github.com/koharu-rs/koharu/compare/0.64.2..0.65.0) - 2026-08-12

### ⛰️  Features

- Updater & improve canvas - ([0b7b5f2](https://github.com/koharu-rs/koharu/commit/0b7b5f295f5e89f7180af0783566f8613623c2d8))

### 🐛 Bug Fixes

- Support multiple GPUs - ([f0acda1](https://github.com/koharu-rs/koharu/commit/f0acda102f0f165828cbc79f2b97740d4e8ca7bb))

### 🚜 Refactor

- Use CEF to replace Tauri - ([920faac](https://github.com/koharu-rs/koharu/commit/920faac6c5cea2209d68ee31588bc5cba3f4f9ee))


## [0.64.2](https://github.com/koharu-rs/koharu/compare/0.64.1..0.64.2) - 2026-08-12

### 🐛 Bug Fixes

- Windows path bug - ([981703c](https://github.com/koharu-rs/koharu/commit/981703c7ad7afffa1871bae80309b3f2b35a5047))
- Support hip 6.x - ([e7e9378](https://github.com/koharu-rs/koharu/commit/e7e93783cbb6e254d21731cad3de96c70dfeb213))


## [0.64.1](https://github.com/koharu-rs/koharu/compare/0.64.0..0.64.1) - 2026-08-12

### 🐛 Bug Fixes

- Only enable bf16 when compute capability >= 80 - ([3b9ca08](https://github.com/koharu-rs/koharu/commit/3b9ca08e3027cb77ae3bec08c74fabf387b4e9ca))


## [0.64.0](https://github.com/koharu-rs/koharu/compare/0.63.5..0.64.0) - 2026-08-12


## [0.63.5](https://github.com/koharu-rs/koharu/compare/0.63.4..0.63.5) - 2026-08-12

### 🐛 Bug Fixes

- Device selection - ([e7a8d07](https://github.com/koharu-rs/koharu/commit/e7a8d075adf86be40dd258c68404561db7e33a1e))


## [0.63.4](https://github.com/koharu-rs/koharu/compare/0.63.3..0.63.4) - 2026-08-11


## [0.63.3](https://github.com/koharu-rs/koharu/compare/0.63.2..0.63.3) - 2026-08-11

### ⚙️ Miscellaneous Tasks

- *(ci)* Skip appimage - ([9d3d913](https://github.com/koharu-rs/koharu/commit/9d3d9131d9ce6cdea96e3fc09e7ed0bed99feeb1))


## [0.63.2](https://github.com/koharu-rs/koharu/compare/0.63.1..0.63.2) - 2026-08-11


## [0.63.1](https://github.com/koharu-rs/koharu/compare/0.63.0..0.63.1) - 2026-08-11


## [0.63.0](https://github.com/koharu-rs/koharu/compare/0.61.2..0.63.0) - 2026-08-11

### ⛰️  Features

- *(llm)* Add Atlas Cloud provider ([#881](https://github.com/koharu-rs/koharu/issues/881)) - ([0fdacd4](https://github.com/koharu-rs/koharu/commit/0fdacd4f1446e2092e11c199951a11b7dc5e0114))
- *(translator)* Add Atlas Cloud provider - ([69d87bf](https://github.com/koharu-rs/koharu/commit/69d87bf4552fb366f382e91ad46291c3f6723115))
- Canvas Scrolling Tweaks ([#897](https://github.com/koharu-rs/koharu/issues/897)) - ([71d0416](https://github.com/koharu-rs/koharu/commit/71d041655be60550ead29012ced683824dfc38a4))
- Delete Page Confirmation ([#809](https://github.com/koharu-rs/koharu/issues/809)) - ([2107843](https://github.com/koharu-rs/koharu/commit/2107843f0c7e2458de5a329980c78575401babb5))
- Added a "delete selected textblocks" button and keyboard shortcut ([#808](https://github.com/koharu-rs/koharu/issues/808)) - ([d62bec2](https://github.com/koharu-rs/koharu/commit/d62bec2a0ea5585f650bccf84bde3971d3b44715))

### 🐛 Bug Fixes

- *(ci)* Update sponsors through pull requests [skip ci] - ([bf78ff0](https://github.com/koharu-rs/koharu/commit/bf78ff0a3b112ab52671810feaee43fb5fc4439b))
- *(sponsors)* Handle anonymous Patreon members [skip ci] - ([d9ef27e](https://github.com/koharu-rs/koharu/commit/d9ef27ed07dab8cbdb8ff6f3cf82972c8b4fee0a))
- Various Delete Function Fixes ([#801](https://github.com/koharu-rs/koharu/issues/801)) - ([e1fced9](https://github.com/koharu-rs/koharu/commit/e1fced9151b9af358025c10f5729b33bdc2d9ba9))
- Allow deleting font size value completely. ([#851](https://github.com/koharu-rs/koharu/issues/851)) - ([f4ce039](https://github.com/koharu-rs/koharu/commit/f4ce03999ed1ae2faaec938dd52c2f41a87d03d9))
- Fix bug where progress indicator doesn't progress ([#845](https://github.com/koharu-rs/koharu/issues/845)) - ([ea1e9f9](https://github.com/koharu-rs/koharu/commit/ea1e9f9fe6fd5de2c1fa814b81fdc7ab4a7aecd5))
- Frontend dist path - ([2dd9a65](https://github.com/koharu-rs/koharu/commit/2dd9a6540d75d0541f630719c893e386a8d80a77))

### 🚜 Refactor

- *(renderer)* Remove google fonts & bundle new fonts - ([90f6793](https://github.com/koharu-rs/koharu/commit/90f6793758df7180d196a499e910b6b77cb54dbd))
- Rebuild scene graph - ([76c7bd0](https://github.com/koharu-rs/koharu/commit/76c7bd0a256864f11a97f92f06663d78810a9240))
- Integrate canvas, storage, renderer, and desktop - ([fddfa9c](https://github.com/koharu-rs/koharu/commit/fddfa9c747d793dba2b3b7a0bbd8b1b45d9eacba))
- Rebuild Koharu application and ML architecture - ([d53d3d7](https://github.com/koharu-rs/koharu/commit/d53d3d702805ba523be74c9daef2fd1fdb317112))
- Split secrets into koharu-secrets - ([430ff6f](https://github.com/koharu-rs/koharu/commit/430ff6f6274ce6c1648c1204721a592dc2b816f1))
- Move crates to crates/ - ([81a3cd1](https://github.com/koharu-rs/koharu/commit/81a3cd135c69c7202325e9c79875a1d28bc44ea4))

### 📚 Documentation

- Small edit to README - ([876dfe9](https://github.com/koharu-rs/koharu/commit/876dfe981948397f9434ed0fb5953c0a60283786))
- Add homebrew - ([4bf2d3e](https://github.com/koharu-rs/koharu/commit/4bf2d3eb0efb77e9bc01001757dc1b2f933d1dc8))

### ⚡ Performance

- Optimize pipeline, rendering, and inpainting - ([eb05f4d](https://github.com/koharu-rs/koharu/commit/eb05f4d275d75296f985ad0a1bdaa3c054d8f9db))

### ⚙️ Miscellaneous Tasks

- *(ci)* Enable GHA - ([a278086](https://github.com/koharu-rs/koharu/commit/a278086acc0de7f95dd0fb3b5f8c07cddf9e70cc))
- *(ci)* Remove docker - ([b224395](https://github.com/koharu-rs/koharu/commit/b224395ff9c1d8bda91c82c6ba54c2a154f002b6))
- *(dev)* Switched to Microsoft recommended way of finding MSVC ([#849](https://github.com/koharu-rs/koharu/issues/849)) - ([00966be](https://github.com/koharu-rs/koharu/commit/00966beef1ba0f069d16b2d62a0a45c388bb922b))
- *(docs)* Update README.md [skip ci] - ([f61c65b](https://github.com/koharu-rs/koharu/commit/f61c65b7104ab4bce9bdf5ff2f692b8667b72988))
- *(ui)* Cleaned up the styling of the text style buttons ([#854](https://github.com/koharu-rs/koharu/issues/854)) - ([6291d50](https://github.com/koharu-rs/koharu/commit/6291d507f4d2c527898368517342d66466eb26b5))
- Update sponsors ([#898](https://github.com/koharu-rs/koharu/issues/898)) - ([d016e46](https://github.com/koharu-rs/koharu/commit/d016e46ba1b69579e065c69e7cbc71a8d6d66f8c))
- Update sponsors ([#896](https://github.com/koharu-rs/koharu/issues/896)) - ([fb31702](https://github.com/koharu-rs/koharu/commit/fb3170202599dcff40ec30bea1e402bcefccc634))
- Update sponsors ([#889](https://github.com/koharu-rs/koharu/issues/889)) - ([9a162fc](https://github.com/koharu-rs/koharu/commit/9a162fcdf067cdd57f8672a841c1463e1d1bc616))
- Update sponsors ([#888](https://github.com/koharu-rs/koharu/issues/888)) - ([7940e03](https://github.com/koharu-rs/koharu/commit/7940e035fcfb349f6c2ce007c8a3ce80189df693))
- Remove mockup - ([59aa81e](https://github.com/koharu-rs/koharu/commit/59aa81ecec73e58fba65f2fef836ac26b5b196e7))
- Update sponsors ([#882](https://github.com/koharu-rs/koharu/issues/882)) - ([dbe3843](https://github.com/koharu-rs/koharu/commit/dbe3843843e5951eca7f04ae679fde03209ece21))
- Add SponsorKit graph automation - ([bb52e2f](https://github.com/koharu-rs/koharu/commit/bb52e2f3ae1d6de9f8cefa1798bd6eaaebe97a95))
- Use wildcard - ([3462e51](https://github.com/koharu-rs/koharu/commit/3462e51e5eb287129fae9b5cd9d97f166c7b860b))
- Stop publishing bare exe on windows - ([a8d3bdc](https://github.com/koharu-rs/koharu/commit/a8d3bdc905a3f2132fac35ea48667ab67c91d669))
- Configure dependabot - ([f54ad1f](https://github.com/koharu-rs/koharu/commit/f54ad1f4b061be2ab322bccc539ac5d49f7f1cf7))

### Build

- Package native runtimes across supported platforms - ([7b79680](https://github.com/koharu-rs/koharu/commit/7b796801fbecdf934f887b1230982ea1179c82f8))


## [0.61.2](https://github.com/koharu-rs/koharu/compare/0.61.1..0.61.2) - 2026-06-16

### 🐛 Bug Fixes

- Upgrade ZLUDA to v6-preview.77 - ([2c34daa](https://github.com/koharu-rs/koharu/commit/2c34daa5117e5b6f530170d365865a01c9b4839b))

### 📚 Documentation

- RUST_LOG=debug - ([90d061c](https://github.com/koharu-rs/koharu/commit/90d061cabc4e63b907cca6fa2fed5a6b9d266119))

### ⚙️ Miscellaneous Tasks

- Update gemini models ([#790](https://github.com/koharu-rs/koharu/issues/790)) - ([2f3d648](https://github.com/koharu-rs/koharu/commit/2f3d64834fd016968640582b7af53c42900c1ae3))


## [0.61.1](https://github.com/koharu-rs/koharu/compare/0.61.0..0.61.1) - 2026-06-11

### 🐛 Bug Fixes

- Pin windows-2022 ([#772](https://github.com/koharu-rs/koharu/issues/772)) - ([8d00453](https://github.com/koharu-rs/koharu/commit/8d004530b4467fa11a3dddc3a58662d5179ebb26))


## [0.61.0](https://github.com/koharu-rs/koharu/compare/0.60.0..0.61.0) - 2026-06-10

### ⛰️  Features

- Page Deletion ([#727](https://github.com/koharu-rs/koharu/issues/727)) - ([639fda7](https://github.com/koharu-rs/koharu/commit/639fda7513562096fe763eee74635013575ce0f4))
- Custom Processing Pipeline ([#744](https://github.com/koharu-rs/koharu/issues/744)) - ([19e1400](https://github.com/koharu-rs/koharu/commit/19e1400331ee5c310427cceb4a6a4c7f9a94a4de))
- Project Deletion ([#753](https://github.com/koharu-rs/koharu/issues/753)) - ([ab82b6f](https://github.com/koharu-rs/koharu/commit/ab82b6f185b5a646efd1ed84803c6f756792707c))

### 📚 Documentation

- Add paddleocr-vl-1.6 and gemma4-12b-it - ([3995dce](https://github.com/koharu-rs/koharu/commit/3995dcea33bf4dff721542730dc28d6424f9cd92))

### ⚙️ Miscellaneous Tasks

- *(dev)* Do not check scripts - ([b29480c](https://github.com/koharu-rs/koharu/commit/b29480cb0fd0267857a66c9a5293b64421eddb1e))
- Add ARM64 build support ([#757](https://github.com/koharu-rs/koharu/issues/757)) - ([2822d18](https://github.com/koharu-rs/koharu/commit/2822d18bc547a298692cc8ad67c7e446394ae5e7))
- Hu-HU label translation ([#762](https://github.com/koharu-rs/koharu/issues/762)) - ([e83ff7b](https://github.com/koharu-rs/koharu/commit/e83ff7b4f53432357afaa90c18dd8204ebc83539))


## [0.60.0](https://github.com/koharu-rs/koharu/compare/0.59.2..0.60.0) - 2026-06-09

### ⛰️  Features

- Add gemma4-12b-it - ([d65d730](https://github.com/koharu-rs/koharu/commit/d65d73045bd6ea5f0652cbf8c5fadf4e6d938737))
- PaddleOCR-VL-1.6 - ([e583a2d](https://github.com/koharu-rs/koharu/commit/e583a2d4199050043e12aebbd15cf196becb694e))
- Add Hungarian language ([#759](https://github.com/koharu-rs/koharu/issues/759)) - ([e86080d](https://github.com/koharu-rs/koharu/commit/e86080daa142c9f48cbe438e29da5d7e721dbdf0))

### ⚙️ Miscellaneous Tasks

- *(dev)* Remove unused script - ([ccecce6](https://github.com/koharu-rs/koharu/commit/ccecce6054314e55e9ec2058b7761084899b3255))
- *(tests)* Remove unused warning - ([4ec5a15](https://github.com/koharu-rs/koharu/commit/4ec5a15b2030a7767340a4a60535537452cbc1eb))


## [0.59.2](https://github.com/koharu-rs/koharu/compare/0.59.1..0.59.2) - 2026-05-23

### 🐛 Bug Fixes

- Orval mock type - ([7f0e58c](https://github.com/koharu-rs/koharu/commit/7f0e58c2a6c6fa995c02285e8971c73368d48e8e))
- Remove Aggressive sceneEpoch Triggering ([#715](https://github.com/koharu-rs/koharu/issues/715)) - ([9a6b98e](https://github.com/koharu-rs/koharu/commit/9a6b98e2bf3e61d3137e9df957c388bba05fbe66))
- Text Layers Rasterizing on PSD Exports ([#710](https://github.com/koharu-rs/koharu/issues/710)) - ([6fb2411](https://github.com/koharu-rs/koharu/commit/6fb2411b714f5316307513ec38c866135dfc6b02))
- Cuda vulkan thread isolation ([#702](https://github.com/koharu-rs/koharu/issues/702)) - ([4b528af](https://github.com/koharu-rs/koharu/commit/4b528af44e013b46db872456cadff79ec8a6d2af))

### ⚙️ Miscellaneous Tasks

- Update README with icon image ([#703](https://github.com/koharu-rs/koharu/issues/703)) - ([19a9b8f](https://github.com/koharu-rs/koharu/commit/19a9b8fdd369cc49b1434243f04b15171e840f50))


## [0.59.1](https://github.com/koharu-rs/koharu/compare/0.59.0..0.59.1) - 2026-05-12

### 🐛 Bug Fixes

- *(llm)* Honor --cpu by zeroing n_gpu_layers ([#309](https://github.com/koharu-rs/koharu/issues/309)) ([#692](https://github.com/koharu-rs/koharu/issues/692)) - ([2a12c2c](https://github.com/koharu-rs/koharu/commit/2a12c2ca1580d330b4848939489dfcdcee42f372))


## [0.59.0](https://github.com/koharu-rs/koharu/compare/0.58.0..0.59.0) - 2026-05-11

### ⛰️  Features

- Font favorite + weights/styles implementation ([#670](https://github.com/koharu-rs/koharu/issues/670)) - ([5ca5677](https://github.com/koharu-rs/koharu/commit/5ca5677a195955a89ccf8cc93e4c336f19a22705))
- Reading Order Dropdown + LTR Reading Order ([#660](https://github.com/koharu-rs/koharu/issues/660)) - ([88625e2](https://github.com/koharu-rs/koharu/commit/88625e28ac0dd7a8be9173f5a44b8ad084453e02))


## [0.58.0](https://github.com/koharu-rs/koharu/compare/0.57.0..0.58.0) - 2026-05-01

### 🐛 Bug Fixes

- Per-block translate - ([0d4f899](https://github.com/koharu-rs/koharu/commit/0d4f899aed0f29df9a82043a08607997d4a99632))
- PSD text placement & editable - ([854209e](https://github.com/koharu-rs/koharu/commit/854209e1ab010fe147e33041615f33b551d708a7))
- Render on textless page - ([b3e9dea](https://github.com/koharu-rs/koharu/commit/b3e9dea3299915b21ba76003e194fb7bd92d8715))
- Black color not apply - ([4ffaa1d](https://github.com/koharu-rs/koharu/commit/4ffaa1dfdc4240570530227f64a7ecfcaa134ed9))
- Manual textbox modification should lock box - ([c43f3a2](https://github.com/koharu-rs/koharu/commit/c43f3a242a37d6c39be877e62e8e8df3d7a54df8))
- I18n languages display names - ([56e0784](https://github.com/koharu-rs/koharu/commit/56e078405483192753a5f025406d4f7bf2120199))


## [0.57.0](https://github.com/koharu-rs/koharu/compare/0.56.0..0.57.0) - 2026-05-01

### ⛰️  Features

- Chinese segmentation jieba - ([a23ebf1](https://github.com/koharu-rs/koharu/commit/a23ebf17515839bbedfdd8495eae9f65c78e114d))
- Anime-text model - ([b1ed7e6](https://github.com/koharu-rs/koharu/commit/b1ed7e6113742f738d0f843c20f673fbd364cc9d))


## [0.56.0](https://github.com/koharu-rs/koharu/compare/0.55.0..0.56.0) - 2026-05-01

### ⛰️  Features

- Better text rendering - ([973be25](https://github.com/koharu-rs/koharu/commit/973be2580d97903bac328714f0c9306b32c2761b))

### ⚙️ Miscellaneous Tasks

- Cleanup unused deps - ([6f82531](https://github.com/koharu-rs/koharu/commit/6f825319a04ad719521be040a3cc357cdb100f6e))

### Fix

- Centering Inconsistencies on Text Render ([#630](https://github.com/koharu-rs/koharu/issues/630)) - ([800c909](https://github.com/koharu-rs/koharu/commit/800c9090688056a6354bedfb497b4069ddbf63bf))


## [0.55.0](https://github.com/koharu-rs/koharu/compare/0.54.0..0.55.0) - 2026-04-28

### ⛰️  Features

- Better text rendering - ([83d79db](https://github.com/koharu-rs/koharu/commit/83d79dbac1dc8c0ae8e34b659f516a97a1be3bbe))


## [0.54.0](https://github.com/koharu-rs/koharu/compare/0.53.0..0.54.0) - 2026-04-28

### ⛰️  Features

- Add more cloud models - ([9c119a1](https://github.com/koharu-rs/koharu/commit/9c119a1e45c9036941da00b1089da8924e074a61))

### 🐛 Bug Fixes

- *(editor)* Delete key removes all selected text blocks ([#559](https://github.com/koharu-rs/koharu/issues/559)) ([#599](https://github.com/koharu-rs/koharu/issues/599)) - ([91cce6f](https://github.com/koharu-rs/koharu/commit/91cce6f72b11e081f300e3251e8d6c31f18cf20f))
- Revert inpainting logic for AOT/Lama ([#609](https://github.com/koharu-rs/koharu/issues/609)) - ([8e92960](https://github.com/koharu-rs/koharu/commit/8e92960faf404cb2e3482eaeb5402813d4a7ca9b))

### Fix

- Brush and Mask Layer not syncing on undo/redo ([#557](https://github.com/koharu-rs/koharu/issues/557)) - ([3cc8ac9](https://github.com/koharu-rs/koharu/commit/3cc8ac9506375c18b1f73457202df08f131baa32))


## [0.53.0](https://github.com/koharu-rs/koharu/compare/0.52.0..0.53.0) - 2026-04-26

### ⛰️  Features

- Qwen3.6 - ([3f0ec29](https://github.com/koharu-rs/koharu/commit/3f0ec29405678579f6e066d542a542cdc1e6ac8f))

### 🐛 Bug Fixes

- Filename overflow - ([c431e82](https://github.com/koharu-rs/koharu/commit/c431e823194e048ee5dee947644906f6b17f54b0))


## [0.52.0](https://github.com/koharu-rs/koharu/compare/0.51.0..0.52.0) - 2026-04-26

### 🐛 Bug Fixes

- *(llm)* Update Gemma 4 model IDs with hyphens ([#581](https://github.com/koharu-rs/koharu/issues/581)) - ([9f3eb17](https://github.com/koharu-rs/koharu/commit/9f3eb17ce8ade1e5f409d8ef526b64c33218ba9a))
- ZLUDA compatibility issues ([#582](https://github.com/koharu-rs/koharu/issues/582)) - ([e9fa6cd](https://github.com/koharu-rs/koharu/commit/e9fa6cdb4daf3acb76ae58b4e42409e268ee8ed6))


## [0.51.0](https://github.com/koharu-rs/koharu/compare/0.50.2..0.51.0) - 2026-04-26

### ⛰️  Features

- Gemma models to gemini models ([#578](https://github.com/koharu-rs/koharu/issues/578)) - ([fa7b9b7](https://github.com/koharu-rs/koharu/commit/fa7b9b7603d142cffc8f0e540f7eb26b6791fb92))

### 🐛 Bug Fixes

- Prefer 4000 port - ([a214dcf](https://github.com/koharu-rs/koharu/commit/a214dcfa89208aa7e3dc4bcb64286daf21c8dfd8))


## [0.50.2](https://github.com/koharu-rs/koharu/compare/0.50.1..0.50.2) - 2026-04-26

### ⚡ Performance

- Prefer bf16 - ([7f6f616](https://github.com/koharu-rs/koharu/commit/7f6f616fdb76c415cab97ca9122e85a887be09e9))


## [0.50.1](https://github.com/koharu-rs/koharu/compare/0.50.0..0.50.1) - 2026-04-26

### 🐛 Bug Fixes

- Include cudnn in zluda - ([33c0aff](https://github.com/koharu-rs/koharu/commit/33c0affbda03e8d9e79a18e23cc05f2d2dc48fe8))
- Do not uppercase translation - ([1afef77](https://github.com/koharu-rs/koharu/commit/1afef7742589212f49608f6f3574169172af25e1))

### 📚 Documentation

- Winget - ([8f9f0eb](https://github.com/koharu-rs/koharu/commit/8f9f0eb1ca3a3ebf8e75c825ec8d3ac1073486c4))

### ⚙️ Miscellaneous Tasks

- Update ko_KR/translation.json ([#573](https://github.com/koharu-rs/koharu/issues/573)) - ([60a2be4](https://github.com/koharu-rs/koharu/commit/60a2be40843d8463bfa9746d83d92de8ec506158))


## [0.50.0](https://github.com/koharu-rs/koharu/compare/0.49.0..0.50.0) - 2026-04-25

### ⛰️  Features

- Collapsible Navigator ([#571](https://github.com/koharu-rs/koharu/issues/571)) - ([8c925f0](https://github.com/koharu-rs/koharu/commit/8c925f0cd5c860e318d5615dfb07206e00a8718d))

### 🐛 Bug Fixes

- *(ui)* Open updater release-note links externally ([#565](https://github.com/koharu-rs/koharu/issues/565)) - ([5f309a7](https://github.com/koharu-rs/koharu/commit/5f309a79364b350762e082dbdbe694bfedb47fb3))
- [**breaking**] Require CUDA compute cap 8.0 - ([4a71a64](https://github.com/koharu-rs/koharu/commit/4a71a64a401bdda55591c00acfcc4f3b034d1bcd))
- Implement universal locale-aware uppercase conversion for all no… ([#572](https://github.com/koharu-rs/koharu/issues/572)) - ([973e2d4](https://github.com/koharu-rs/koharu/commit/973e2d465d90c900b3d4cfff35cab4553a8105b1))
- Implement universal locale-aware uppercase conversion using ICU ([#567](https://github.com/koharu-rs/koharu/issues/567)) - ([ca4cf81](https://github.com/koharu-rs/koharu/commit/ca4cf81724d0ae61722fa9b5afbe7ad00c743848))

### 📚 Documentation

- Add codex - ([8b90145](https://github.com/koharu-rs/koharu/commit/8b90145260cb1a2ba16ace48db38e6f8ece45425))

### ⚡ Performance

- FLUX.2 improvements - ([a66436f](https://github.com/koharu-rs/koharu/commit/a66436f75668389742f25e89a3349e6841659789))

### ⚙️ Miscellaneous Tasks

- Add Winget Releaser workflow ([#570](https://github.com/koharu-rs/koharu/issues/570)) - ([e4529ed](https://github.com/koharu-rs/koharu/commit/e4529edba9aad4f2a16029eb23591edf33dad1a0))


## [0.49.0](https://github.com/koharu-rs/koharu/compare/0.48.0..0.49.0) - 2026-04-25

### ⛰️  Features

- Codex integration - ([9d8af42](https://github.com/koharu-rs/koharu/commit/9d8af427a563432957c9f1acb70189829966a943))

### 🐛 Bug Fixes

- Only apply speech bubble mask logic to flux.2 - ([5e29e13](https://github.com/koharu-rs/koharu/commit/5e29e136b0a31161e79edf19fba649d07a04d69e))

### 📚 Documentation

- Add FLUX.2 Klein 4B - ([9d33bb6](https://github.com/koharu-rs/koharu/commit/9d33bb6a73d76ca564baf65b08b9fb33dc061ea1))


## [0.48.0](https://github.com/koharu-rs/koharu/compare/0.47.8..0.48.0) - 2026-04-24

### ⛰️  Features

- Refactor Brush Tool Settings to Sub-ToolRail panel ([#537](https://github.com/koharu-rs/koharu/issues/537)) - ([d30ca44](https://github.com/koharu-rs/koharu/commit/d30ca44d8fe91a4c7f98538e7174e22374b90046))
- Flux.2 Klein inpainting - ([ac81ff7](https://github.com/koharu-rs/koharu/commit/ac81ff7850b2168572252048b8d000de0e07d6e2))
- Koharu-ai crate - ([87acca5](https://github.com/koharu-rs/koharu/commit/87acca53a93b71e8237af37ad138821cc487f4b2))

### 🚜 Refactor

- Move keyring to koharu-runtime - ([9821bf7](https://github.com/koharu-rs/koharu/commit/9821bf7cec33a5915507490ab5b50b22d615e941))

### ⚡ Performance

- Use small-decoder for flux-2-klein-4b - ([dfe33a3](https://github.com/koharu-rs/koharu/commit/dfe33a367c0f9e277d00727425a68772de218b16))

### ⚙️ Miscellaneous Tasks

- *(dev)* Fix args parsing - ([e331a6e](https://github.com/koharu-rs/koharu/commit/e331a6e0b1883f0386ac81f767b7957678a4bc0b))


## [0.47.8](https://github.com/koharu-rs/koharu/compare/0.47.7..0.47.8) - 2026-04-23

### 🐛 Bug Fixes

- Show auto when not manual override for font size - ([e2f1d2b](https://github.com/koharu-rs/koharu/commit/e2f1d2b9462f2cab3b57e80888cb8e45cb03f6c6))

### 📚 Documentation

- Update to match current implementation - ([0f2a31b](https://github.com/koharu-rs/koharu/commit/0f2a31bc7ec2a390513181031249d1027a0c5114))
- Improve readme - ([6095446](https://github.com/koharu-rs/koharu/commit/6095446104dd9715fa0f625dbc0fa2d4537a4a4b))

### ⚙️ Miscellaneous Tasks

- Rust 1.95.0 clippy fix - ([a1ba983](https://github.com/koharu-rs/koharu/commit/a1ba983ee5f23d94d4d746f99159fbed7c67dc62))


## [0.47.7](https://github.com/koharu-rs/koharu/compare/0.47.6..0.47.7) - 2026-04-22

### 🐛 Bug Fixes

- Repeat guard for paddleocr-vl - ([103bb2c](https://github.com/koharu-rs/koharu/commit/103bb2c5252886ef12d97a68b80f2f73e9f8b0bf))

### ⚙️ Miscellaneous Tasks

- Adjust MAX_NEW_TOKENS to 256 - ([4cff3ea](https://github.com/koharu-rs/koharu/commit/4cff3eaf9d0ed0cdda17529f2acff60a3c7bd178))


## [0.47.6](https://github.com/koharu-rs/koharu/compare/0.47.5..0.47.6) - 2026-04-22

### 🐛 Bug Fixes

- Add repetition_penalty to PaddleOcrVl - ([ae80ce9](https://github.com/koharu-rs/koharu/commit/ae80ce9aa54197b8095d3d32a964e704d9ef25c3))

### ⚙️ Miscellaneous Tasks

- Make clippy happy - ([c38ac38](https://github.com/koharu-rs/koharu/commit/c38ac38062bf2b0f0c1257ae11e1eeec9b4c2994))


## [0.47.5](https://github.com/koharu-rs/koharu/compare/0.47.4..0.47.5) - 2026-04-22

### 🐛 Bug Fixes

- Keyring on Linux - ([6ee6aed](https://github.com/koharu-rs/koharu/commit/6ee6aed139d5a83a4c77b40e500ec13111da7d61))

### ⚙️ Miscellaneous Tasks

- Make clippy happy - ([0472ea9](https://github.com/koharu-rs/koharu/commit/0472ea9fe8256c6c20653ec9c3e72b9f57fa8ef1))


## [0.47.4](https://github.com/koharu-rs/koharu/compare/0.47.3..0.47.4) - 2026-04-21

### 🐛 Bug Fixes

- Panic when fail to bootstrap - ([5c01ade](https://github.com/koharu-rs/koharu/commit/5c01ade0804664e9e5180620bdccc689f64b696c))


## [0.47.3](https://github.com/koharu-rs/koharu/compare/0.47.2..0.47.3) - 2026-04-21

### 📚 Documentation

- Contributing - ([c6efe47](https://github.com/koharu-rs/koharu/commit/c6efe474dd6d4ddbbeb968c3710873c762914b6a))

### ⚙️ Miscellaneous Tasks

- Panic handler - ([facc424](https://github.com/koharu-rs/koharu/commit/facc424dfdc3c3f82a287ff95413ce0dac78b3b1))
- Remove unnecessary dependencies ([#527](https://github.com/koharu-rs/koharu/issues/527)) - ([3f8d464](https://github.com/koharu-rs/koharu/commit/3f8d464f5e746ce1ea4ca81ed01b8ca39fddb968))


## [0.47.2](https://github.com/koharu-rs/koharu/compare/0.47.1..0.47.2) - 2026-04-20

### ⚡ Performance

- Improve inpainting - ([6f1494a](https://github.com/koharu-rs/koharu/commit/6f1494af238616cac6cfdcdd9941eb702fe8b404))


## [0.47.1](https://github.com/koharu-rs/koharu/compare/0.47.0..0.47.1) - 2026-04-20

### 🐛 Bug Fixes

- Inpainting OOM & pipeline error handling - ([aeda77d](https://github.com/koharu-rs/koharu/commit/aeda77d085ba22679e5361a3368d982ab87661f6))


## [0.47.0](https://github.com/koharu-rs/koharu/compare/0.46.0..0.47.0) - 2026-04-20

### ⛰️  Features

- Keybind ui tweaks, redo/undo configuration ([#517](https://github.com/koharu-rs/koharu/issues/517)) - ([c13a2ee](https://github.com/koharu-rs/koharu/commit/c13a2ee3bfbe1b6909f254a3a3f1016de03e8a30))

### 🐛 Bug Fixes

- *(i18n)* Show language names in their native locale ([#518](https://github.com/koharu-rs/koharu/issues/518)) - ([211f658](https://github.com/koharu-rs/koharu/commit/211f65826b2eaac94cb257afb6e51a92b5d52e66))
- Brush tool where it doesn't render every stroke after the first - ([c72979c](https://github.com/koharu-rs/koharu/commit/c72979cb97fe489ba2e11f2ef71e8438bf981caf))
- Download stuck at 100% sometimes - ([9ef226a](https://github.com/koharu-rs/koharu/commit/9ef226ac76b4f17545adac30fd8334382f8bf300))


## [0.46.0](https://github.com/koharu-rs/koharu/compare/0.45.3..0.46.0) - 2026-04-20

### ⛰️  Features

- Add Belarusian translation option ([#512](https://github.com/koharu-rs/koharu/issues/512)) - ([3b0c9a3](https://github.com/koharu-rs/koharu/commit/3b0c9a31a865a7fb366767f89fe00f060d9cf116))

### 🐛 Bug Fixes

- Render panel throw an error when no page selected - ([ea455b7](https://github.com/koharu-rs/koharu/commit/ea455b746337827f4f1f2667de36ab9f65903598))
- Improve llm dropdown list - ([fff194d](https://github.com/koharu-rs/koharu/commit/fff194df134acd43f8d9573d82fc2688d9946906))
- Bold/italic cause postcard unable reopen - ([c62b050](https://github.com/koharu-rs/koharu/commit/c62b050d802a188f8a974acb8b9f37bd637b7139))
- Global color override per-block color - ([5156d51](https://github.com/koharu-rs/koharu/commit/5156d51f9d2855535bd9250d801f6c6193bd69b7))
- Auto render not pass default font - ([df61113](https://github.com/koharu-rs/koharu/commit/df611134105ea91b905b354d6ee6fe6c59c7ede8))
- Pipeline stop when no text to render - ([25a5de9](https://github.com/koharu-rs/koharu/commit/25a5de95e303a0271fc20a3ab5d92095a380a41b))
- AssetNotFound("index.html") - ([7c711d5](https://github.com/koharu-rs/koharu/commit/7c711d5b6a0605a54ce619d63b686bd8f211ccf2))

### ⚙️ Miscellaneous Tasks

- *(sentry)* Enable session tracking - ([e677200](https://github.com/koharu-rs/koharu/commit/e677200a3c2ccd53982b35e76e21c70158bcbc5d))
- Configure sentry sample rate to 0.1 - ([a2bba3a](https://github.com/koharu-rs/koharu/commit/a2bba3aeaa12cb668356ca2035937aef7dc6331b))


## [0.45.3](https://github.com/koharu-rs/koharu/compare/0.45.2..0.45.3) - 2026-04-19

### 🐛 Bug Fixes

- Normalizes invalid pipeline engine names back to the stage defaults - ([890fb2b](https://github.com/koharu-rs/koharu/commit/890fb2b3b934c58bdafa05aec1d3d66007aaff20))
- Text overlapping - ([39a872c](https://github.com/koharu-rs/koharu/commit/39a872cb0399f604d618c7f7b17f322b16e2c1f3))


## [0.45.2](https://github.com/koharu-rs/koharu/compare/0.45.1..0.45.2) - 2026-04-19

### 🐛 Bug Fixes

- Add bootstrap step - ([e70fc65](https://github.com/koharu-rs/koharu/commit/e70fc656f31c95d93d221282b2f1cfa486045c19))


## [0.45.1](https://github.com/koharu-rs/koharu/compare/0.45.0..0.45.1) - 2026-04-19

### 🐛 Bug Fixes

- Broken export - ([08d32e5](https://github.com/koharu-rs/koharu/commit/08d32e511c6543269c389ea1ae95c651933abded))


## [0.45.0](https://github.com/koharu-rs/koharu/compare/0.44.6..0.45.0) - 2026-04-19

### ⛰️  Features

- *(app)* CLI pipeline binary for full-image regression testing - ([8413df6](https://github.com/koharu-rs/koharu/commit/8413df69578b00e186230f0e5b73bcf36478ba75))
- *(app)* Pipeline engine system with inventory-registered engines - ([05dffa1](https://github.com/koharu-rs/koharu/commit/05dffa180dcd8c8908e641f315b88eb5dad19271))
- *(ui)* Shadcn primitive additions + polish + locale updates - ([7ba57cf](https://github.com/koharu-rs/koharu/commit/7ba57cf72afcda4fbd3f1c4f1c5043811cfcdb48))
- Improve text rendering ux - ([f8d096c](https://github.com/koharu-rs/koharu/commit/f8d096c42fb9a9cc8d4b4f10edd4753525d734d8))
- Multi-selection on ui - ([ef295f0](https://github.com/koharu-rs/koharu/commit/ef295f0b7b3f8a433122d75cce11152bb08ecef5))

### 🐛 Bug Fixes

- Arabic and mixed text rendering ([#500](https://github.com/koharu-rs/koharu/issues/500)) - ([cb1ce23](https://github.com/koharu-rs/koharu/commit/cb1ce234fdab0bfcbe01ed4db381532bfbcc7619))
- Make clippy happy - ([c4ef119](https://github.com/koharu-rs/koharu/commit/c4ef1198c55a24d5f0cb092856f4a72d86291b66))

### 🚜 Refactor

- *(app)* Replace monolithic engine/io with session + history + blobs - ([8eb4a95](https://github.com/koharu-rs/koharu/commit/8eb4a9579fd47873a9404c8286e25813ed076cb9))
- *(core)* Rewrite data model as Scene + Op + content-addressed blobs - ([0cf9ac6](https://github.com/koharu-rs/koharu/commit/0cf9ac6ec3993b61660a69a2cdf54bd3697dfe54))
- *(ml)* Shared TextRegion/TextDirection types for pipeline engines - ([3e4b068](https://github.com/koharu-rs/koharu/commit/3e4b068e83dbc12cc7cc4fb8253abf448db7d45c))
- *(psd)* Rewrite export around new Scene/Page/Node model - ([24155b7](https://github.com/koharu-rs/koharu/commit/24155b744aa44a547055a870a6a8b8a9907b5aa8))
- *(renderer)* Bubble-aware latin layout with BubbleIndex lookup - ([6e68231](https://github.com/koharu-rs/koharu/commit/6e682313f9f86b6ee82a2c8f68beedbfa62e5c85))
- *(rpc)* Axum router with typed routes, SSE events, binary I/O - ([092fee3](https://github.com/koharu-rs/koharu/commit/092fee3a770ded30a5b21be03e7b103318ff0ade))
- *(runtime)* Tauri shell + downloads queue for the v2 backend - ([436885a](https://github.com/koharu-rs/koharu/commit/436885ac584848c9a196049f2df8a5c70bb79cff))
- *(ui)* Menu, settings, welcome, navigator + error/loading chrome - ([7731a38](https://github.com/koharu-rs/koharu/commit/7731a3890c1e4534ac4b77652f6f45aad9f976a1))
- *(ui)* Rewrite editor canvas + right-panel components - ([97f6cb3](https://github.com/koharu-rs/koharu/commit/97f6cb36f4192de4096f048fee1e6d7022b7316b))
- *(ui)* Rewrite hooks around the new scene snapshot + selection store - ([86effa9](https://github.com/koharu-rs/koharu/commit/86effa9aa246b4687723d23bcaa3d1eaef9af425))
- *(ui)* Backend-as-truth state layer (ops / io / stores / events) - ([e7f70a8](https://github.com/koharu-rs/koharu/commit/e7f70a83e526b56002e8190c439832b7d8fb4f42))
- *(ui)* Regenerate orval client against the v2 axum router - ([d2c7ebc](https://github.com/koharu-rs/koharu/commit/d2c7ebc56c0282cf7b5475602e82d4a6302af535))
- Remove cudnn - ([720c8aa](https://github.com/koharu-rs/koharu/commit/720c8aab137759d77d78bb254d760061089e264e))
- Remove e2e - ([fbd739b](https://github.com/koharu-rs/koharu/commit/fbd739b435787596c496da95a65bf596b4ba44d0))
- Remove bubbleDetector - ([c6b28a0](https://github.com/koharu-rs/koharu/commit/c6b28a024a68b481ada57db57cddbe416de6d591))

### 📚 Documentation

- Update demo images - ([5bc33d4](https://github.com/koharu-rs/koharu/commit/5bc33d4d50cffe0e838568c2601c1b2450246b85))
- Update demo images - ([f703f2f](https://github.com/koharu-rs/koharu/commit/f703f2f5fd3ae31c241bb8b724880c8be90005ce))

### 🧪 Testing

- Ignore provider_secret_set_and_clear - ([00b327a](https://github.com/koharu-rs/koharu/commit/00b327af6ff611b1f63861cfd624ffced2bdbf79))
- Fix unit test - ([4ef5c03](https://github.com/koharu-rs/koharu/commit/4ef5c03cbd560cdcec9b918ecd5a8b77cdbaca46))
- Rust integration tests + Vitest UI tests - ([14a73e8](https://github.com/koharu-rs/koharu/commit/14a73e8fb99fc4a0eab13b8f113bf5c52b078699))

### ⚙️ Miscellaneous Tasks

- *(fix)* Add missing client - ([48009ab](https://github.com/koharu-rs/koharu/commit/48009ab2221aabc858a6a85a8561efc862942539))
- Add i18n keys - ([ed3ec95](https://github.com/koharu-rs/koharu/commit/ed3ec95334bf43fa0b22d6b2885d1df4747c8f0c))
- Run Rust integration tests and Vitest UI tests - ([fbf208d](https://github.com/koharu-rs/koharu/commit/fbf208db2da40984096acf0b406d18f8a83dbd5e))
- Workspace config + next.js + tauri build glue for v2 - ([4c1f5c5](https://github.com/koharu-rs/koharu/commit/4c1f5c560baaed6e094d3e7926ee7c772fc12f61))


## [0.44.6](https://github.com/koharu-rs/koharu/compare/0.44.5..0.44.6) - 2026-04-16

### ⛰️  Features

- Add Caiyun translation provider ([#478](https://github.com/koharu-rs/koharu/issues/478)) - ([f7fca6d](https://github.com/koharu-rs/koharu/commit/f7fca6dfbe93125a800db7bb178d48e50c6e4207))

### 🐛 Bug Fixes

- RTL Support and Text Alignment Overhaul ([#475](https://github.com/koharu-rs/koharu/issues/475)) - ([5411daf](https://github.com/koharu-rs/koharu/commit/5411daf27b4e5600fd4ab4de314c3763cbd69b96))
- Default font not being applied in processing ([#456](https://github.com/koharu-rs/koharu/issues/456)) - ([d0d1a56](https://github.com/koharu-rs/koharu/commit/d0d1a5688ba6d7ca70799cc86bc3865993f7b529))
- Resolve black ([#000000](https://github.com/koharu-rs/koharu/issues/000000)) text color not applying in render controls ([#482](https://github.com/koharu-rs/koharu/issues/482)) - ([7748937](https://github.com/koharu-rs/koharu/commit/77489374ba96d92754ee4ceb430f1c8e5e68e872))
- Incorrect sorting by image name ([#455](https://github.com/koharu-rs/koharu/issues/455)) - ([3bdf850](https://github.com/koharu-rs/koharu/commit/3bdf8506c67e15d51940573fbc42824fe926640a))

### 📚 Documentation

- Add Portuguese (pt-BR) docs and assets ([#476](https://github.com/koharu-rs/koharu/issues/476)) - ([15dba78](https://github.com/koharu-rs/koharu/commit/15dba783725b5d50fe2d917a4f5df1e598a6a516))

### ⚙️ Miscellaneous Tasks

- Build pt-BR docs and fix Portuguese wording ([#481](https://github.com/koharu-rs/koharu/issues/481)) - ([5edb16e](https://github.com/koharu-rs/koharu/commit/5edb16e1d91ad2fc466e0f69ce22cd0c96aefe87))
- Replace prettier with oxfmt and apply formatting ([#472](https://github.com/koharu-rs/koharu/issues/472)) - ([19be246](https://github.com/koharu-rs/koharu/commit/19be246108f8c479ebde8f21c706bc83cd859ab7))


## [0.44.5](https://github.com/koharu-rs/koharu/compare/0.44.4..0.44.5) - 2026-04-15

### ⛰️  Features

- Portable mode ([#415](https://github.com/koharu-rs/koharu/issues/415)) - ([332f55b](https://github.com/koharu-rs/koharu/commit/332f55b78d7a941c52c2e424b9ac1f4b58a52c76))

### 📚 Documentation

- Runtime & model downloads - ([0a913e9](https://github.com/koharu-rs/koharu/commit/0a913e99ed32e3a585e0511d66b2aaee852811bf))


## [0.44.4](https://github.com/koharu-rs/koharu/compare/0.44.3..0.44.4) - 2026-04-15

### 🐛 Bug Fixes

- Resolve incorrect ZLUDA DLLs usage ([#442](https://github.com/koharu-rs/koharu/issues/442)) ([#458](https://github.com/koharu-rs/koharu/issues/458)) - ([63bf6c1](https://github.com/koharu-rs/koharu/commit/63bf6c1c6c5844ac4bfc2e01a24546a870abd1b0))


## [0.44.3](https://github.com/koharu-rs/koharu/compare/0.44.2..0.44.3) - 2026-04-15

### 🐛 Bug Fixes

- Load correct ZLUDA DLLs - ([b3385d0](https://github.com/koharu-rs/koharu/commit/b3385d031fc8c15e02d36bf53aae37b0a8b92bc6))

### 📚 Documentation

- Improve README formatting and add resource links - ([1c8ad74](https://github.com/koharu-rs/koharu/commit/1c8ad742592b0d078c719acf4136f1d70c51ef5d))


## [0.44.2](https://github.com/koharu-rs/koharu/compare/0.44.1..0.44.2) - 2026-04-14

### 🐛 Bug Fixes

- Upgrade zluda to v6-preview.64 - ([23d97e5](https://github.com/koharu-rs/koharu/commit/23d97e552fb9d460ceb0d772c7823518efb36eef))


## [0.44.1](https://github.com/koharu-rs/koharu/compare/0.44.0..0.44.1) - 2026-04-14

### 🐛 Bug Fixes

- Sentry setup - ([7fa180b](https://github.com/koharu-rs/koharu/commit/7fa180b2ae343e625097602a8710afd97c394170))

### ⚙️ Miscellaneous Tasks

- Add oxc linting to CI and fix warnings ([#435](https://github.com/koharu-rs/koharu/issues/435)) - ([fbe8535](https://github.com/koharu-rs/koharu/commit/fbe853584b3279b8a94b18a5ab3b1d5c89019d9e))
- Add confirmation message to Portuguese translations ([#430](https://github.com/koharu-rs/koharu/issues/430)) - ([07963ad](https://github.com/koharu-rs/koharu/commit/07963ad23145378efe21ecebf39d045be683804b))
- Fix welcome workflow - ([94ae12b](https://github.com/koharu-rs/koharu/commit/94ae12b9ac46f002bbfca1a09ea6a0ea397fc3a9))
- Add OXLint for linting the UI code ([#432](https://github.com/koharu-rs/koharu/issues/432)) - ([9912409](https://github.com/koharu-rs/koharu/commit/9912409f080469b05eba02413f13897396531d70))
- Add Docker deployment ([#401](https://github.com/koharu-rs/koharu/issues/401)) - ([ff9f95c](https://github.com/koharu-rs/koharu/commit/ff9f95caae675a6f1b3b7734fecf974b22fd7ba2))
- Add missing SENTRY_AUTH_TOKEN - ([82e8c46](https://github.com/koharu-rs/koharu/commit/82e8c461162847d10771894de49e172cdce24702))


## [0.44.0](https://github.com/koharu-rs/koharu/compare/0.43.2..0.44.0) - 2026-04-13

### ⛰️  Features

- *(mt)* DeepL/Google as koharu-llm providers ([#357](https://github.com/koharu-rs/koharu/issues/357)) - ([5bf565f](https://github.com/koharu-rs/koharu/commit/5bf565f98a222f40cdbea4705d76e9cd3d462a31))
- *(ui)* Add model search to llm popover ([#409](https://github.com/koharu-rs/koharu/issues/409)) - ([654583f](https://github.com/koharu-rs/koharu/commit/654583f77b3479df1e4465df5ecfe5b1537407ea))
- Add keybind configuration in settings ([#411](https://github.com/koharu-rs/koharu/issues/411)) - ([bb471fd](https://github.com/koharu-rs/koharu/commit/bb471fdb87c5dc2b295f579949e768c21376f7cc))
- Tool keybind and Brush Outline on canvas implementation ([#396](https://github.com/koharu-rs/koharu/issues/396)) - ([05ccbc8](https://github.com/koharu-rs/koharu/commit/05ccbc8b8c2abdb6aa44320ae78a47f487bff227))
- Updater - ([a61bb75](https://github.com/koharu-rs/koharu/commit/a61bb756f4d373530971cf3fa68627b46d4390bc))
- Sentry integration - ([1e3462a](https://github.com/koharu-rs/koharu/commit/1e3462aaeadefa9122ab42d0bc59b147557daf8a))
- Remove segmentation mask detections outside of detected text blocks ([#378](https://github.com/koharu-rs/koharu/issues/378)) - ([b51c007](https://github.com/koharu-rs/koharu/commit/b51c0077d3b39ac3aee74f4e1c0f24120f4ec116))
- Add AMD GPU support via ZLUDA ([#362](https://github.com/koharu-rs/koharu/issues/362)) - ([759985b](https://github.com/koharu-rs/koharu/commit/759985b74bd240c8d92fcc60d9e843a9b89b398e))
- Implementing --host cli parameter ([#328](https://github.com/koharu-rs/koharu/issues/328)) - ([8238a7c](https://github.com/koharu-rs/koharu/commit/8238a7cd19223ea7e1614811aff785474ef75011))

### 🐛 Bug Fixes

- *(renderer)* Add thai font fallback ([#370](https://github.com/koharu-rs/koharu/issues/370)) - ([d0a14f2](https://github.com/koharu-rs/koharu/commit/d0a14f29641cdb3176ecdfd2771ad4c8102fc97a))
- No current document selected ([#394](https://github.com/koharu-rs/koharu/issues/394)) - ([c86578e](https://github.com/koharu-rs/koharu/commit/c86578e26abec22c9c6b28c2f88a673d18beaed0))
- Linking and updater - ([8d70da2](https://github.com/koharu-rs/koharu/commit/8d70da286e36665888599184d5a434e991c9174d))
- Add `get_document_id_for_index` mcp tool ([#377](https://github.com/koharu-rs/koharu/issues/377)) - ([d264853](https://github.com/koharu-rs/koharu/commit/d264853bc525ef25b6ea8c4ba08a3a67a8ca52f0))
- Allow Segmentation Mask to be viewed outside of Eraser and Repair Brush Tools ([#358](https://github.com/koharu-rs/koharu/issues/358)) - ([41c50d4](https://github.com/koharu-rs/koharu/commit/41c50d4e525226f5da77fc3850b92b99609f394a))

### 🚜 Refactor

- *(llm)* Deel & google translate ([#361](https://github.com/koharu-rs/koharu/issues/361)) - ([09c43a0](https://github.com/koharu-rs/koharu/commit/09c43a0ab58c432fff92f60003f483259429d435))

### 📚 Documentation

- Correct download button label ([#418](https://github.com/koharu-rs/koharu/issues/418)) - ([557662a](https://github.com/koharu-rs/koharu/commit/557662ac431f737107d5101d3a592d58964143a7))
- Update text rendering to include RTL - ([63fd98c](https://github.com/koharu-rs/koharu/commit/63fd98c2ef74465631deec212e09ff16792c0794))
- Update data privacy note - ([a78fdd6](https://github.com/koharu-rs/koharu/commit/a78fdd676c2fb36fcc39ac1a727b9697d8aef86a))
- Update developement section - ([a3c01a2](https://github.com/koharu-rs/koharu/commit/a3c01a2e7ab84b89d1bd0502f25251cda4f60299))
- Remove cudnn - ([caf9cec](https://github.com/koharu-rs/koharu/commit/caf9cecb263da333f294c361331d7249e556c017))
- Include zluda - ([b72338f](https://github.com/koharu-rs/koharu/commit/b72338f64e315187d5ab9b6aaa385ebe2ebba8da))
- Add technical term links - ([b886699](https://github.com/koharu-rs/koharu/commit/b8866999b55abb2e992e4be15b56b36af5955276))
- Mention text rendering - ([422c653](https://github.com/koharu-rs/koharu/commit/422c6536568088bbbb65bc6d8dd67e1fc569f122))
- Improve readme - ([2300986](https://github.com/koharu-rs/koharu/commit/2300986e100f0e03aa432bbe2c19be48499cbcc2))

### ⚙️ Miscellaneous Tasks

- *(ci)* Ignore scripts and generated - ([2bb81ae](https://github.com/koharu-rs/koharu/commit/2bb81aeba59b9192061cd3203b1d40dcb099ddd7))
- Enhance PR workflow with issue support and messages - ([e286f58](https://github.com/koharu-rs/koharu/commit/e286f5858abd88ccfdc22236981ac5def525bfcf))
- Simplify name - ([472e15c](https://github.com/koharu-rs/koharu/commit/472e15c995696364ba50d3898b2d63193ecad51a))
- Enhance workflow - ([686d710](https://github.com/koharu-rs/koharu/commit/686d7103c7ed0e703141e5713f08149d29c188ce))
- Add workflow to summarize new issues with AI - ([ce9d4c2](https://github.com/koharu-rs/koharu/commit/ce9d4c289ed46b20f108f8cee1bafa182a21dc0c))
- Enable Sentry only for production builds ([#397](https://github.com/koharu-rs/koharu/issues/397)) - ([bc38c49](https://github.com/koharu-rs/koharu/commit/bc38c49206f2256c69bd52831915da568f5fbb65))
- Update CODEOWNERS - ([b6972d2](https://github.com/koharu-rs/koharu/commit/b6972d2becf534f784e9b6565c5bf61fa5a66d95))


## [0.43.2](https://github.com/koharu-rs/koharu/compare/0.43.1..0.43.2) - 2026-04-06

### ⛰️  Features

- Change sort_manga_read_order algorithm for better ordering ([#349](https://github.com/koharu-rs/koharu/issues/349)) - ([3b31ecc](https://github.com/koharu-rs/koharu/commit/3b31eccee898a89eb2879928b25371a48c2d4851))

### 🐛 Bug Fixes

- *(ui)* Keep process-all semantics for single-image batches - ([5f99fbf](https://github.com/koharu-rs/koharu/commit/5f99fbf071b89987c12c8ee36a0c520a44c10fa6))
- Store app-level global font - ([a2eeb1c](https://github.com/koharu-rs/koharu/commit/a2eeb1c6628001d85ec7b2b75805c1f46b78e5ca))
- Cl path error on dev script, ([#348](https://github.com/koharu-rs/koharu/issues/348)) - ([d0885a8](https://github.com/koharu-rs/koharu/commit/d0885a8fbd36a60924feba55004e6a5085dedd4d))
- Preserve font inheritance when editing defaults - ([215a5b6](https://github.com/koharu-rs/koharu/commit/215a5b6e74c70519f1d145b32605f51232503e86))
- Persist font selection to document default when block is selected - ([434d27f](https://github.com/koharu-rs/koharu/commit/434d27fb691574f00b0f79f559ffa899d69e3fb9))
- Apply selected global font - ([142fb63](https://github.com/koharu-rs/koharu/commit/142fb6360749de4a2e15d02661af344cbb42b6b1))
- Batch procssing pipeline - ([537f088](https://github.com/koharu-rs/koharu/commit/537f088bba316f7f4006cd7d099c7a0e69328bd0))
- Enhance pipeline processing - ([d8e3bce](https://github.com/koharu-rs/koharu/commit/d8e3bced01de2e560309a41c9c54a02d95aa58d5))


## [0.43.1](https://github.com/koharu-rs/koharu/compare/0.43.0..0.43.1) - 2026-04-05

### 🐛 Bug Fixes

- Qwen3.5 template - ([eecfafe](https://github.com/koharu-rs/koharu/commit/eecfafe6a4f0aa1d87002e57a9f939c675dbcf63))

### 📚 Documentation

- List more LLMs - ([37162b9](https://github.com/koharu-rs/koharu/commit/37162b9565bde61940562a998b3699310e0d789f))

### ⚙️ Miscellaneous Tasks

- Fix tests - ([d530cbe](https://github.com/koharu-rs/koharu/commit/d530cbe1d530388c22d8b980edcc83db79e3ac63))


## [0.43.0](https://github.com/koharu-rs/koharu/compare/0.42.4..0.43.0) - 2026-04-05

### ⛰️  Features

- Custom system prompt - ([d3e6b06](https://github.com/koharu-rs/koharu/commit/d3e6b0650c24552367e073fe9e446bd8c7acdea2))
- Add uncensored LLMs - ([7814d1e](https://github.com/koharu-rs/koharu/commit/7814d1efad9d66a801521ef693d3136553f38be4))
- Add gemma4 and qwen3.5 models - ([e6262e4](https://github.com/koharu-rs/koharu/commit/e6262e49e92ce7b7cac853df9d31835faa3b9a98))
- Replce lfm2-350m-enjp-mt with lfm2.5-1.2b-instruct - ([4d2e5ef](https://github.com/koharu-rs/koharu/commit/4d2e5ef42905fa4aa0c8f7294f3fc58c1e002272))
- Update llama.cpp to b8665 - ([cd86637](https://github.com/koharu-rs/koharu/commit/cd866371a074cfb374cd5f6a5327e98f6c2ccb82))
- Google fonts - ([177767f](https://github.com/koharu-rs/koharu/commit/177767f1132208a2c909f5446f5fcfa01dec6ef9))

### 🐛 Bug Fixes

- *(ui)* Invalidate stale font style - ([d12cec0](https://github.com/koharu-rs/koharu/commit/d12cec0c299d6e4295691c55f39598d173bf9ead))
- Scroll on canvas - ([bfc0aef](https://github.com/koharu-rs/koharu/commit/bfc0aefa9f20118608b183df070e72ebb39810d7))

### ⚙️ Miscellaneous Tasks

- *(ui)* Rename section name - ([d6bf317](https://github.com/koharu-rs/koharu/commit/d6bf31729d8acea7f8c2691bee639b89a9e2f5ce))
- Format code - ([04b9034](https://github.com/koharu-rs/koharu/commit/04b90343d5c564729f41eca1bb2ef9b1bcb2c2c1))
- Format code - ([65bb821](https://github.com/koharu-rs/koharu/commit/65bb821e1a79aafca46a288ac1b51bccc43ef90c))


## [0.42.4](https://github.com/koharu-rs/koharu/compare/0.42.3..0.42.4) - 2026-04-05

### 🐛 Bug Fixes

- Http timeouts - ([676495f](https://github.com/koharu-rs/koharu/commit/676495f96179907b162a57f6453808e7f2c97ab7))


## [0.42.3](https://github.com/koharu-rs/koharu/compare/0.42.2..0.42.3) - 2026-04-05

### 🐛 Bug Fixes

- Predict stroke color - ([53617b6](https://github.com/koharu-rs/koharu/commit/53617b62c5d20f11011974f932c4d1a433a02199))
- Pin libz-sys to 1.1.25 - ([cae9542](https://github.com/koharu-rs/koharu/commit/cae9542a3aaf49a0b3c9e0da917b4e70e7308102))

### 📚 Documentation

- Rephrase - ([7d27635](https://github.com/koharu-rs/koharu/commit/7d27635b6aa75950c691922ea9d6c81f77dcfcc8))

### 🧪 Testing

- Remove outdated - ([31f13dc](https://github.com/koharu-rs/koharu/commit/31f13dcf0ac1d37aa4eb76e6289c0f71a2781372))

### ⚙️ Miscellaneous Tasks

- Remove ts-rs env - ([ef5cb84](https://github.com/koharu-rs/koharu/commit/ef5cb84812aa687d4070a84e4fd75d1b48a46aab))
- Disable github changelog - ([3847dcd](https://github.com/koharu-rs/koharu/commit/3847dcdde45a699b119a827ef9f016693b2447cf))


## [0.42.2](https://github.com/koharu-rs/koharu/compare/0.42.1..0.42.2) - 2026-04-04

### 🐛 Bug Fixes

- Cuda startup failure - ([766662b](https://github.com/koharu-rs/koharu/commit/766662beaa293e54e98bdf6c35c5447830a25525))

### 📚 Documentation

- Reflect new models - ([873236b](https://github.com/koharu-rs/koharu/commit/873236b7a0225475e7c9a43c349dfa2300163142))


## [0.42.1](https://github.com/koharu-rs/koharu/compare/0.42.0..0.42.1) - 2026-04-04

### 🐛 Bug Fixes

- Tauri remote url - ([770a477](https://github.com/koharu-rs/koharu/commit/770a477213d15bcc81cb6cc59fdb3c2b93482216))


## [0.42.0](https://github.com/koharu-rs/koharu/compare/0.41.4..0.42.0) - 2026-04-04

### ⛰️  Features

- *(ui)* Settings dialog, i18n, and initialization screen - ([290904d](https://github.com/koharu-rs/koharu/commit/290904db966c5fe293d972353a17803c5cad8015))
- Sort manga reading order - ([18f2b42](https://github.com/koharu-rs/koharu/commit/18f2b42ebaa50fb23655bc116fae11ff40999f2c))
- Blob API, bubble/AOT-inpainting models, and rendering redesign - ([004a94a](https://github.com/koharu-rs/koharu/commit/004a94a005c3c3a0ffaa14dd411af578ab2237be))
- Custom tracing layer and log suppression - ([aa91dbd](https://github.com/koharu-rs/koharu/commit/aa91dbd7e36268b09224c810ce6b23fd34652eab))
- Pluggable engine system with DAG pipeline - ([c84cfad](https://github.com/koharu-rs/koharu/commit/c84cfad0751e43bf980179d856a9146885bbb971))
- Add Portuguese (pt-BR) translations ([#317](https://github.com/koharu-rs/koharu/issues/317)) - ([ed6e4ac](https://github.com/koharu-rs/koharu/commit/ed6e4ac157687af3d6810bcbfd4d1f2e2f3420fe))
- Disabling keyring using --no-keyring ([#308](https://github.com/koharu-rs/koharu/issues/308)) - ([f470146](https://github.com/koharu-rs/koharu/commit/f470146e1b017f225e9ef797df942ed5c5a27f81))
- Add Korean (ko-KR) locale and translate ([#316](https://github.com/koharu-rs/koharu/issues/316)) - ([1d1b3df](https://github.com/koharu-rs/koharu/commit/1d1b3df09d49874584aa8e8cb42f0d2796c918b1))
- Add Turkish UI localization ([#315](https://github.com/koharu-rs/koharu/issues/315)) - ([4a99909](https://github.com/koharu-rs/koharu/commit/4a99909118c103dde880176c7edb4324a53d0b98))

### 🚜 Refactor

- *(ui)* Centralize error handling with XState - ([e29b31e](https://github.com/koharu-rs/koharu/commit/e29b31ebdf6bcdc760f60df889cccfbfe8681b95))
- Simplify Tauri setup and dev server - ([f301793](https://github.com/koharu-rs/koharu/commit/f3017931daee53999bbf878038e6260d6599b7a5))
- Rewrite backend storage, config, and runtime - ([ed48490](https://github.com/koharu-rs/koharu/commit/ed48490d715a13039fabf839573029adc119f2fe))
- OpenAPI codegen with utoipa and Orval - ([1502ac0](https://github.com/koharu-rs/koharu/commit/1502ac04d2b53b85a9aaae6067a3c5917a3d6d8f))

### ⚡ Performance

- Improve ctd - ([ae85e1a](https://github.com/koharu-rs/koharu/commit/ae85e1ac57b12e04c69b005af943a2faeee9c44b))

### ⚙️ Miscellaneous Tasks

- Remove macos warnings - ([58e5391](https://github.com/koharu-rs/koharu/commit/58e539104d4c60621f549f31fec2b5f944e96199))


## [0.41.4](https://github.com/koharu-rs/koharu/compare/0.41.3..0.41.4) - 2026-03-30

### ⚙️ Miscellaneous Tasks

- Use explicit tauri cli package in release - ([64cadbc](https://github.com/koharu-rs/koharu/commit/64cadbc4fcdcb16879df4591de07676ee08032e9))


## [0.41.3](https://github.com/koharu-rs/koharu/compare/0.41.2..0.41.3) - 2026-03-30

### ⚙️ Miscellaneous Tasks

- Use npx tauri for release builds - ([ea2a80b](https://github.com/koharu-rs/koharu/commit/ea2a80b688f4aad148be55ae78d6650c995a6b69))


## [0.41.2](https://github.com/koharu-rs/koharu/compare/0.41.1..0.41.2) - 2026-03-30

### ⚙️ Miscellaneous Tasks

- Download trusted-signing-cli from release - ([b686601](https://github.com/koharu-rs/koharu/commit/b6866015cbe8a695cb4f6415e35720afec31b644))


## [0.41.1](https://github.com/koharu-rs/koharu/compare/0.41.0..0.41.1) - 2026-03-30

### 🐛 Bug Fixes

- *(macos)* Allow downloaded llama runtimes to load - ([bb3e7d3](https://github.com/koharu-rs/koharu/commit/bb3e7d37680f1c5b2aa66078f19cb910eb3eeae3))


## [0.41.0](https://github.com/koharu-rs/koharu/compare/0.40.1..0.41.0) - 2026-03-30

### ⛰️  Features

- *(ui)* LLM multi-preset configuration ([#282](https://github.com/koharu-rs/koharu/issues/282)) - ([bcd9df1](https://github.com/koharu-rs/koharu/commit/bcd9df15a58bda1e19f9cb0c6742294dc8e7d2d0))
- Bootstrap window - ([288fcc7](https://github.com/koharu-rs/koharu/commit/288fcc7022c31bf8e79539357dbc04033fdc78f2))
- Llama.cpp-based paddleocr-vl-1.5 - ([5c4b7c1](https://github.com/koharu-rs/koharu/commit/5c4b7c1cabae636f470a9d5a406a6c639a1aeb31))
- Integrate llama.cpp - ([30db042](https://github.com/koharu-rs/koharu/commit/30db0424b70f21695aedfacb9a71bb3f1b2e794a))
- Llama.cpp crate - ([0465ff7](https://github.com/koharu-rs/koharu/commit/0465ff7eae8d4e47fdb3855ea523e170196290be))
- Add open folder import, CUDA 13.2 build fixes, local LLM settin… ([#271](https://github.com/koharu-rs/koharu/issues/271)) - ([83615e7](https://github.com/koharu-rs/koharu/commit/83615e7bbf52d68f38faf931c00b579cf58ccfb8))

### 🐛 Bug Fixes

- *(linux)* Load native libraryes by using explicit path to resolve missing libggml errors on Unix systems ([#295](https://github.com/koharu-rs/koharu/issues/295)) - ([5b0a3c1](https://github.com/koharu-rs/koharu/commit/5b0a3c1a7d32c033b83173fe4448cee470d0ac42))
- Pipeline crash when no text blocks detected ([#291](https://github.com/koharu-rs/koharu/issues/291)) - ([82454e0](https://github.com/koharu-rs/koharu/commit/82454e03722358d1d50c4c9309c999d40dfb482d))
- Prevent koharu-llm from recompiling on every build ([#289](https://github.com/koharu-rs/koharu/issues/289)) - ([1ccf02c](https://github.com/koharu-rs/koharu/commit/1ccf02c767a00753f39db5f4e38ca06fb65934ee))
- Avoid full document cloning in API endpoints to speed up image switching ([#279](https://github.com/koharu-rs/koharu/issues/279)) - ([46d47f8](https://github.com/koharu-rs/koharu/commit/46d47f86f0f2f7e01216da6e37945001dc29b40c))
- Nvcc build failure on linux - ([8808b12](https://github.com/koharu-rs/koharu/commit/8808b12492dc73e257819f0cb6245f12a88e7ead))
- Revert cudaforge - ([1e0bac8](https://github.com/koharu-rs/koharu/commit/1e0bac816e45a0883f9656d1c4f167d349cfb4a4))
- Pin candle commit - ([0eae785](https://github.com/koharu-rs/koharu/commit/0eae7857b789e3d54b8d501cbb8f24c820b0bf6c))
- Cast log level to i32 for previous level storage ([#273](https://github.com/koharu-rs/koharu/issues/273)) - ([b22ade6](https://github.com/koharu-rs/koharu/commit/b22ade66e45fb87f961b99fd1519ee07b286227f))
- Shared llama.cpp backend - ([f8db7d9](https://github.com/koharu-rs/koharu/commit/f8db7d9053979eb0dcbf506bb13b278e32b31505))
- Ui issue and automatic code formatting :v ([#272](https://github.com/koharu-rs/koharu/issues/272)) - ([08e4170](https://github.com/koharu-rs/koharu/commit/08e4170f7fc622c98c3ba477897ae4b1666003e1))
- Align paddleocr-vl impl with transformers - ([879c8da](https://github.com/koharu-rs/koharu/commit/879c8da4b622159746608e7ffa08ae236d461467))
- Remove normalize_ocr_text - ([ca64093](https://github.com/koharu-rs/koharu/commit/ca640939e6baf7322dafb49a67334cf0bbed5d43))

### 🚜 Refactor

- Merge crates - ([98f90f7](https://github.com/koharu-rs/koharu/commit/98f90f7412bec282d65f1b840a425200e74e82f8))
- Koharu-runtime - ([e78b2d2](https://github.com/koharu-rs/koharu/commit/e78b2d24060501c9a4f09246f7b639006f3c6348))

### 📚 Documentation

- Fix broken link - ([b1a4565](https://github.com/koharu-rs/koharu/commit/b1a45659c2065018d3471fedb067a9f42152f051))
- Fix readme img link - ([2e66e8d](https://github.com/koharu-rs/koharu/commit/2e66e8d4ee018ac5cea970ca911de61d418fa41a))
- Ja-JP translation - ([daa4b10](https://github.com/koharu-rs/koharu/commit/daa4b10bf064519ee6a842b3132fddb37cccb0a2))
- Zh-CN translations - ([90e6a29](https://github.com/koharu-rs/koharu/commit/90e6a29cadbf583b30f4b331928744b2a4fd34c4))
- Text rendering - ([3780b1c](https://github.com/koharu-rs/koharu/commit/3780b1c3e4a1197c4783e11aad94ec018c21ed54))
- Open graph - ([c013790](https://github.com/koharu-rs/koharu/commit/c013790178ff10c47ecb5b775791201413d3f5e6))
- More content - ([13e07b2](https://github.com/koharu-rs/koharu/commit/13e07b21fb0a486b25c9910372e88b74d0933abd))
- Add llama.cpp - ([d607a67](https://github.com/koharu-rs/koharu/commit/d607a6742c2c850561e9e8f118f95841583ab1f7))
- Homepage - ([ebd16c8](https://github.com/koharu-rs/koharu/commit/ebd16c8ff51e5ad9c3fdb099a06c9361f9608150))
- Add site - ([b8f34a0](https://github.com/koharu-rs/koharu/commit/b8f34a043fca3a556400f38e06a3f30777977e7a))
- Update models section - ([f9987ca](https://github.com/koharu-rs/koharu/commit/f9987ca1d157939ccafc174d0c5849909e4fbd21))

### ⚡ Performance

- Fix paddleocr-vl - ([c367543](https://github.com/koharu-rs/koharu/commit/c367543b11ef391b81eb16ef3e684557d9a8f987))

### ⚙️ Miscellaneous Tasks

- *(cargo)* Update deps - ([d73b2ad](https://github.com/koharu-rs/koharu/commit/d73b2ad8082493f3b316b1c46fb1ae81f1a3f617))
- *(dev)* Fix hydration warning - ([042cdb6](https://github.com/koharu-rs/koharu/commit/042cdb6cd892abf13b1b11a5b2413dc374d867c5))
- *(i18n)* Add missing translations - ([ea899a7](https://github.com/koharu-rs/koharu/commit/ea899a7e445a5c16ca6f43b73e190569afde993f))
- Make clippy happy - ([55575a7](https://github.com/koharu-rs/koharu/commit/55575a7f6f82af25d935fa1c8897eeb0810bb114))
- Rename integration tests to unit tests - ([623a55f](https://github.com/koharu-rs/koharu/commit/623a55fe7cd21117047a088fde607d65865eda19))
- Disable ml models integration tests - ([2df4fca](https://github.com/koharu-rs/koharu/commit/2df4fca2a95e34f3c3559e2b0183462652cea3fe))
- Cache bun packages and Next.js build output ([#290](https://github.com/koharu-rs/koharu/issues/290)) - ([b17ead9](https://github.com/koharu-rs/koharu/commit/b17ead9cea8243fd0ae8e8a44717fbaecf8786d5))
- Make clippy happy - ([8af2862](https://github.com/koharu-rs/koharu/commit/8af2862cc17eba9607fdb1894cd84b5fe77a6494))
- Vendor paddleocr-vl - ([8003e9b](https://github.com/koharu-rs/koharu/commit/8003e9bf8a41d327b28e334db989c28b4d69060a))


## [0.40.1](https://github.com/koharu-rs/koharu/compare/0.40.0..0.40.1) - 2026-03-21

### ⚙️ Miscellaneous Tasks

- Add github token - ([1269cdd](https://github.com/koharu-rs/koharu/commit/1269cdde0137428eee3b880165e6d1f5819d17cb))


## [0.40.0](https://github.com/koharu-rs/koharu/compare/0.39.0..0.40.0) - 2026-03-21

### ⛰️  Features

- Wire new models - ([ef54307](https://github.com/koharu-rs/koharu/commit/ef54307643633da38cb2f1ec0c4677907eba06e6))
- Manga-text-segmentation-2025 model - ([2e7209e](https://github.com/koharu-rs/koharu/commit/2e7209eb1fe9480131473a0eecec2e30356507b7))
- Paddleocr-vl-1.5 model - ([1b0f45e](https://github.com/koharu-rs/koharu/commit/1b0f45e76ff45d0b0d1f84647798994e08f72f92))
- Pp-doclayout-v3 model - ([3724003](https://github.com/koharu-rs/koharu/commit/3724003fd031b192a21e8568418bc2c571b8c066))

### 🐛 Bug Fixes

- Refine mask - ([4e4a7ca](https://github.com/koharu-rs/koharu/commit/4e4a7ca98911fdace1845756515f0dc255f9ee59))
- Use f32 for paddleocr-vl - ([0534100](https://github.com/koharu-rs/koharu/commit/05341008fe912ecae8d7d1d51e457705a9c0c601))

### ⚡ Performance

- Speedup detection & ocr - ([2e5eb9c](https://github.com/koharu-rs/koharu/commit/2e5eb9c85386b4b6190078b07364c53c5e3f8ba0))

### ⚙️ Miscellaneous Tasks

- Add refine manga109 script - ([42ddd88](https://github.com/koharu-rs/koharu/commit/42ddd88d4164905511d2a4333d2ee3e0af0d312c))


## [0.39.0](https://github.com/koharu-rs/koharu/compare/0.38.1..0.39.0) - 2026-03-19

### ⛰️  Features

- Add bg-BG lang - ([327120a](https://github.com/koharu-rs/koharu/commit/327120a279f838e3ee22a8614ea96c131c2a8b0a))
- Support more languages - ([9b84b51](https://github.com/koharu-rs/koharu/commit/9b84b5145fd8b01d492c7b1fb0dfc501ba0182a2))
- Export to psd - ([89b9ed2](https://github.com/koharu-rs/koharu/commit/89b9ed2158a37ef95b02300e0903684889b9da83))
- Add delete functionality to text blocks ([#245](https://github.com/koharu-rs/koharu/issues/245)) - ([d28a260](https://github.com/koharu-rs/koharu/commit/d28a2609c8f01fe4943ae20d41174451d1bf0b0c))

### 🐛 Bug Fixes

- Global font not applied - ([17382cf](https://github.com/koharu-rs/koharu/commit/17382cf2394a1d42145bac049d9f874605e3950d))
- Llm list not loaded - ([3446a09](https://github.com/koharu-rs/koharu/commit/3446a0936df098ee2ebcfc2ab23b9a15c50eec90))
- Text box ordering regression - ([c451d84](https://github.com/koharu-rs/koharu/commit/c451d84fe720dee08127db5a08ad2a8c1df8816e))
- Style & ui build - ([a7246b1](https://github.com/koharu-rs/koharu/commit/a7246b160d01916f4da9b63708030aed6c7762de))

### ⚙️ Miscellaneous Tasks

- I18n consistent - ([09e4f25](https://github.com/koharu-rs/koharu/commit/09e4f25d1d56bbc3a9073ef6230e4cf97549d0c1))
- Speed up linux - ([5d71b64](https://github.com/koharu-rs/koharu/commit/5d71b648987fb3b20315a71167a7e5cc729ee5d3))
- Speed up cuda install - ([c59b3d9](https://github.com/koharu-rs/koharu/commit/c59b3d9604020af26e9cae7bee52e310c096a18b))
- Add release notes - ([d5e3101](https://github.com/koharu-rs/koharu/commit/d5e3101ac84036fdc90fac725ce5848751cf2de8))


## [0.38.1](https://github.com/koharu-rs/koharu/compare/0.38.0..0.38.1) - 2026-03-17

### 🐛 Bug Fixes

- Fallback to cpu if nvidia driver doesn't support cuda 13.1 - ([f3a8f74](https://github.com/koharu-rs/koharu/commit/f3a8f743605185cb6d7c4c297fbde681078f7a3f))
- Compare_blocks_for_reading_order panics - ([103b93e](https://github.com/koharu-rs/koharu/commit/103b93e4d3e65623b4d17e1aef5120eab5a843a6))
- Headless on linux - ([1878064](https://github.com/koharu-rs/koharu/commit/18780641a326a504b6991a76030cc8116d9d8eff))

### 🚜 Refactor

- Simplify string serialization - ([dae1647](https://github.com/koharu-rs/koharu/commit/dae164746989af050d197531915551ef3273c3c0))

### ⚙️ Miscellaneous Tasks

- Update deps - ([0eb93c9](https://github.com/koharu-rs/koharu/commit/0eb93c9ef02d6a9fa10b3114a5af2c48e19dbea1))


## [0.38.0](https://github.com/koharu-rs/koharu/compare/0.37.0..0.38.0) - 2026-03-16

### ⛰️  Features

- OpenAi Compatible - ([9570a45](https://github.com/koharu-rs/koharu/commit/9570a4590f7dae26852186dbf49e2656c42ec622))
- Add Deepseek provider ([#235](https://github.com/koharu-rs/koharu/issues/235)) - ([69d9421](https://github.com/koharu-rs/koharu/commit/69d94211ce2a1e5ea3d4074a8ba6b1d0177fd73e))
- Implement API provider support with OpenAI, Gemini, and Claude integration - ([c6a47ce](https://github.com/koharu-rs/koharu/commit/c6a47cee2b7faa3dbd61d44bac4c2c3970fcc7b1))

### 🐛 Bug Fixes

- Settings page scrollarea - ([19d0f4f](https://github.com/koharu-rs/koharu/commit/19d0f4fb981cd6b957ebd104a1be5f6d16f2ffb3))
- Remove unnecessary check for Tauri in Providers component - ([7c08c2a](https://github.com/koharu-rs/koharu/commit/7c08c2af8d37bd720fa61f4774cb3fc2179d881f))
- Integrations test - ([44b4162](https://github.com/koharu-rs/koharu/commit/44b416216da6e09de18beafc55fef992d5dcf4dd))
- Use keyring credential deletion API - ([c78a021](https://github.com/koharu-rs/koharu/commit/c78a021d12b7ac7014e6560ad227d805f230cefe))

### 🚜 Refactor

- Switch ws to http - ([32ef47c](https://github.com/koharu-rs/koharu/commit/32ef47c6c97a2a5a0c411f2369137b3348e817d1))
- Avoid race condition - ([23f7d9f](https://github.com/koharu-rs/koharu/commit/23f7d9fb9b4e9fcbab16ce317660cb91576ce15f))
- Merge koharu-api into koharu-types - ([b499c50](https://github.com/koharu-rs/koharu/commit/b499c50f333fdeb8bfa92843ff01141080dffdaf))

### 📚 Documentation

- Add openai-compatible - ([550014a](https://github.com/koharu-rs/koharu/commit/550014a80e91b8f02d7de62658f67cefc32af789))
- Fix broken links - ([23b2063](https://github.com/koharu-rs/koharu/commit/23b2063fa6430d9f80d4b8079f59e1c1f091877e))
- Add ja & zh README - ([926dc02](https://github.com/koharu-rs/koharu/commit/926dc02e18617d7c210949128bd3a5b39cb1aba2))
- Fix typo - ([7ccbc9b](https://github.com/koharu-rs/koharu/commit/7ccbc9bbcc355fc7bb233fb4f0d0cc56b9ace244))
- Remove ja and zh-CN readme - ([b39a150](https://github.com/koharu-rs/koharu/commit/b39a1507ec25f4fe0b6d572a4ad70f61738c0b65))
- Fix typo - ([e481ae5](https://github.com/koharu-rs/koharu/commit/e481ae50e88337fc7fa948f1d8c40b4e520ec63d))

### ⚙️ Miscellaneous Tasks

- Update deps - ([9cdec47](https://github.com/koharu-rs/koharu/commit/9cdec475fb901fbefce0e62dc9ec05de454d2f6c))
- Format ui - ([cf466b6](https://github.com/koharu-rs/koharu/commit/cf466b6d00be814d27170d70a4bf99475de715bc))
- Rename LICENSE - ([fd0ad72](https://github.com/koharu-rs/koharu/commit/fd0ad7278121cfa85cb9b57b9778cdc48bb85a1d))
- Remove APACHE license - ([375c880](https://github.com/koharu-rs/koharu/commit/375c8800ead93cfbfa6ae7a854b34020d83439a1))
- Add cargo fmt - ([58fc0e8](https://github.com/koharu-rs/koharu/commit/58fc0e84a4ecb24d8f2382c54e5258af2fafe68d))


## [0.37.0](https://github.com/koharu-rs/koharu/compare/0.36.1..0.37.0) - 2026-03-11

### ⛰️  Features

- Add bulk export - ([1398b03](https://github.com/koharu-rs/koharu/commit/1398b0355cc9822adbd751e8db3beef4679e6eec))
- Enhance color picker - ([baed0b0](https://github.com/koharu-rs/koharu/commit/baed0b00aafbf756f895dfdb20a7ebf1621a6232))
- Block-aware inpainting - ([b292ea4](https://github.com/koharu-rs/koharu/commit/b292ea40635770701dbe14b3c63475826615709c))
- Add mit48px OCR backend - ([fbab2ef](https://github.com/koharu-rs/koharu/commit/fbab2efdd0e276b916465ab7d01ee7629cf17e2e))
- Overhaul comic text detector pipeline - ([bdcb933](https://github.com/koharu-rs/koharu/commit/bdcb933035c107aefa5432841cedb15c73f73d3d))

### 🐛 Bug Fixes

- *(renderer)* Manual size, do not auto-expand. - ([e9a26f1](https://github.com/koharu-rs/koharu/commit/e9a26f1b1c3076b830f0752a02a48f5111859312))
- *(renderer)* Handle new line break - ([bb18ba9](https://github.com/koharu-rs/koharu/commit/bb18ba9748377599c5348f640e48ebb09b7ec86a))
- *(ui)* Do not automatically display Inpainted Layer when creating new text box or adjusting text box size - ([c235dd1](https://github.com/koharu-rs/koharu/commit/c235dd18ee0f7e0691b6a1bb932ab134bd858fef))
- Normalize ocr text - ([17fa5f6](https://github.com/koharu-rs/koharu/commit/17fa5f62c729086b855d8849b22a697d44099527))
- Improve hunyuan result - ([f4962ab](https://github.com/koharu-rs/koharu/commit/f4962ab3a978bcde81f7ba0151e63602d69d5947))
- Korean text (Hangul) incorrectly rendered vertically in tall text blocks - ([0d55c6c](https://github.com/koharu-rs/koharu/commit/0d55c6cb160be6a1a856769524a6f0fb9ef262e2))
- Do not automatically apply Repair Brush in boxes at the "Detect" step - ([556442a](https://github.com/koharu-rs/koharu/commit/556442a70a64d6f4fde6983c50cd4a0edcf280e5))
- Adjust LLM generate options - ([704d858](https://github.com/koharu-rs/koharu/commit/704d858ea0e67d9f41db0089f55403a9330640d6))

### 🧪 Testing

- Remove unless test - ([6c38a75](https://github.com/koharu-rs/koharu/commit/6c38a75be5f10af3bcd7d264f79d642d6d385103))

### ⚙️ Miscellaneous Tasks

- *(dev)* Fix cudnn path - ([19d67d8](https://github.com/koharu-rs/koharu/commit/19d67d83ec3e1efe30a4585423315d911e2787d2))
- Upload portable exe - ([8f5eb50](https://github.com/koharu-rs/koharu/commit/8f5eb503f4cfeb404075520c1141e4144166600a))


## [0.36.1](https://github.com/koharu-rs/koharu/compare/0.36.0..0.36.1) - 2026-03-08

### 🐛 Bug Fixes

- Unable to resize text box on latin text box - ([c3eb3af](https://github.com/koharu-rs/koharu/commit/c3eb3afa01de3557379fef860d22d4cec777699b))


## [0.36.0](https://github.com/koharu-rs/koharu/compare/0.35.0..0.36.0) - 2026-03-08

### ⛰️  Features

- *(ui)* Move font settings to tabs - ([5de019c](https://github.com/koharu-rs/koharu/commit/5de019c677d8de0a1559daa98a6444e8b0cea5b9))
- Structured prompt - ([6882aae](https://github.com/koharu-rs/koharu/commit/6882aae16e53c11b3d70961482d214200a3f94e8))
- Text align options - ([1f2ee01](https://github.com/koharu-rs/koharu/commit/1f2ee0162e0c2b19fa812780e812f007e10ad50c))
- Improve english text rendering & layout - ([62c2556](https://github.com/koharu-rs/koharu/commit/62c255602f4bb63fd83cfc6be9bcff6a562a975d))
- Punctuation normalization in vertical mode - ([62fc37a](https://github.com/koharu-rs/koharu/commit/62fc37ab574597241d6b666ed270861fda01cbc2))
- Centering full-width punctuation in vertical layout - ([3b87b49](https://github.com/koharu-rs/koharu/commit/3b87b492709fd36197405327dd934db293cadcf9))
- Add italic, bold, border - ([24894d4](https://github.com/koharu-rs/koharu/commit/24894d48094f24e6b600b0d3677662f08543a606))

### 🐛 Bug Fixes

- Global font family & disable image transition - ([42ca4e8](https://github.com/koharu-rs/koharu/commit/42ca4e8695077414270dda95854f891d1456404d))
- Fix: smooth text editing
Fixes #197 - ([8de0019](https://github.com/koharu-rs/koharu/commit/8de00194dd20a1a742099926de8145739ddc18ec))

### 📚 Documentation

- New screenshots - ([1a980ec](https://github.com/koharu-rs/koharu/commit/1a980ecce805e508852f9cff566739632b5568bb))
- Add zh-CN readme - ([77f01ab](https://github.com/koharu-rs/koharu/commit/77f01abada35a17f29711df9e436b12827b71832))
- Add note for cuda driver - ([cfdacfb](https://github.com/koharu-rs/koharu/commit/cfdacfbb073420dc16fca11a10d712a3774c57bb))

### ⚙️ Miscellaneous Tasks

- Strip quotes from translated text - ([0501c54](https://github.com/koharu-rs/koharu/commit/0501c546772cf332a7525aff53e8a515b46d044e))
- Make clippy happy - ([8464b17](https://github.com/koharu-rs/koharu/commit/8464b1775fbe710491065681af85ed33e391f6f4))


## [0.35.0](https://github.com/koharu-rs/koharu/compare/0.34.0..0.35.0) - 2026-03-07

### ⛰️  Features

- Implement error handling and UI for RPC errors - ([64e762c](https://github.com/koharu-rs/koharu/commit/64e762c9d0787c9782036462c455c13e280d1ee7))
- Add loading indicators for pipeline step buttons - ([b50aac1](https://github.com/koharu-rs/koharu/commit/b50aac1748a60e1364879136e3442382c5e0ce5a))
- Add 'Add Documents' functionality - ([8083949](https://github.com/koharu-rs/koharu/commit/80839494c94d8f643737b6bd633bdb9205781081))
- Add Spanish translations and update language options ([#198](https://github.com/koharu-rs/koharu/issues/198)) - ([a9b0091](https://github.com/koharu-rs/koharu/commit/a9b00912391b8ebcf68d6220d1cd8659e95f915f))
- Add `ru-RU` translations ([#195](https://github.com/koharu-rs/koharu/issues/195)) - ([bbde259](https://github.com/koharu-rs/koharu/commit/bbde259e416c4d6abd716a8878e4265cc97c24ec))

### 🐛 Bug Fixes

- For issue https://github.com/koharu-rs/koharu/issues/197 - ([760eccd](https://github.com/koharu-rs/koharu/commit/760eccd1b6548d8ba04a15565c2b10a3067b99d4))

### 🚜 Refactor

- Testable ui - ([ae044ce](https://github.com/koharu-rs/koharu/commit/ae044ce8b765ea978775d90f757ed5bcb6ab56de))
- Reduce duplicates in ui - ([e6244fb](https://github.com/koharu-rs/koharu/commit/e6244fbd3214d1f9cfbbdfe6f0a95397436ef522))
- Reduce duplicates - ([06ef2f7](https://github.com/koharu-rs/koharu/commit/06ef2f76cb9726370a08dedfbadf21e681c91bf7))

### 🧪 Testing

- E2e - ([383b777](https://github.com/koharu-rs/koharu/commit/383b77733d05da64ae3895e29340690923a4401c))

### ⚙️ Miscellaneous Tasks

- Update deps - ([211ae37](https://github.com/koharu-rs/koharu/commit/211ae376ac9a5293f05cf6921bd345b9251c9d19))


## [0.34.0](https://github.com/koharu-rs/koharu/compare/0.33.0..0.34.0) - 2026-02-21

### ⛰️  Features

- Feat: persist font family
close #176 - ([3837499](https://github.com/koharu-rs/koharu/commit/3837499196bb218e14e973cdc4cfb4901003ef12))

### 🚜 Refactor

- Remove sys-locale - ([e3f180b](https://github.com/koharu-rs/koharu/commit/e3f180bdf479eeca9fe6cbb7c5682153220ae2d0))
- Simplify device name logic - ([cd0eb2f](https://github.com/koharu-rs/koharu/commit/cd0eb2fa41f1f841e9553f3218ae810ac797db8d))

### 📚 Documentation

- Tidy changelog - ([c24e00c](https://github.com/koharu-rs/koharu/commit/c24e00c28140c31e91d3fe89168b829efff0d440))
- Update copyright year to 2026 and owner to Mayo Takanashi in license files. - ([85ddf52](https://github.com/koharu-rs/koharu/commit/85ddf52832fafacf1dc1d585bc1cacc90ab7dd6e))
- Update READMEs to include Linux in the list of supported pre-built binary platforms. - ([0a4ba70](https://github.com/koharu-rs/koharu/commit/0a4ba70e518b69d641692ef28f60facc2b0133de))

### ⚙️ Miscellaneous Tasks

- Disable ad shown by i18next - ([2e19d48](https://github.com/koharu-rs/koharu/commit/2e19d48c1a96e1e159bdda5d46ed956a1e72dae4))
- Remove unused fonts - ([0c6d19d](https://github.com/koharu-rs/koharu/commit/0c6d19db564e88d6bbf971adfd6dbe9eb2984bdd))
- Update rust deps - ([d2cc55a](https://github.com/koharu-rs/koharu/commit/d2cc55a2e223bd05335cab384069fb522d960c89))
- Update deps - ([172913d](https://github.com/koharu-rs/koharu/commit/172913dc543e14967867267308421d15522d6c1f))
- Remove unused deps - ([6af61fc](https://github.com/koharu-rs/koharu/commit/6af61fc29a75283fbaa28f64ee590d95c9f47432))


## [0.33.0](https://github.com/koharu-rs/koharu/compare/0.32.8..0.33.0) - 2026-02-14

### ⛰️  Features

- Mcp server - ([d31f7df](https://github.com/koharu-rs/koharu/commit/d31f7dfdd666cf2d9ccd4262b4bfb8461f34f670))

### 🚜 Refactor

- Split modules - ([860f474](https://github.com/koharu-rs/koharu/commit/860f474dfa00e13e418be4f79913c40293fec60c))
- Remove unused result wrapper - ([96e2b19](https://github.com/koharu-rs/koharu/commit/96e2b193b92792e55cf9222d90ceba11fb4ebe68))

### 📚 Documentation

- Do not mention 7z - ([efdaa3b](https://github.com/koharu-rs/koharu/commit/efdaa3b3e96aacbe638e581171af9029c5d7b14d))

### ⚙️ Miscellaneous Tasks

- Remove portable path - ([990af47](https://github.com/koharu-rs/koharu/commit/990af47522e0ae9c6a8989ccdbb655e32f9b0c0f))


## [0.32.8](https://github.com/koharu-rs/koharu/compare/0.32.7..0.32.8) - 2026-02-11

### 🐛 Bug Fixes

- Fix: race condition in ui
Fixes #170 - ([88e6e7a](https://github.com/koharu-rs/koharu/commit/88e6e7aadeafb0aa2c80cd8ecee2abd0ad696a22))

### ⚙️ Miscellaneous Tasks

- Remove lint-stage & husky - ([8ac5b18](https://github.com/koharu-rs/koharu/commit/8ac5b18a3a2fab1ac2c368f6a11bcfb6d36bb009))


## [0.32.7](https://github.com/koharu-rs/koharu/compare/0.32.6..0.32.7) - 2026-02-11

### 🐛 Bug Fixes

- Add polyfill for file system api - ([d6c7362](https://github.com/koharu-rs/koharu/commit/d6c73624c6fd692479013dcfa55bfe2777ed01de))


## [0.32.6](https://github.com/koharu-rs/koharu/compare/0.32.5..0.32.6) - 2026-02-11

### ⚙️ Miscellaneous Tasks

- Update deps - ([f1cf37b](https://github.com/koharu-rs/koharu/commit/f1cf37b60f6accb7dc2c6d4f5a154a9a5b34c0a9))


## [0.32.5](https://github.com/koharu-rs/koharu/compare/0.32.4..0.32.5) - 2026-02-11

### 🐛 Bug Fixes

- Update tauri pubkey - ([bcc3f2d](https://github.com/koharu-rs/koharu/commit/bcc3f2da5618ecfa529745625cacf4f830b00ee4))


## [0.32.4](https://github.com/koharu-rs/koharu/compare/0.32.3..0.32.4) - 2026-02-11

### 🐛 Bug Fixes

- Update tauri pubkey - ([d3234b4](https://github.com/koharu-rs/koharu/commit/d3234b4f7474209340d62877f3192914c8556f30))


## [0.32.3](https://github.com/koharu-rs/koharu/compare/0.32.2..0.32.3) - 2026-02-11

### 🐛 Bug Fixes

- Update tauri key - ([50bfad4](https://github.com/koharu-rs/koharu/commit/50bfad47f64d6887ff84eb35c1c2a0733488d4bc))


## [0.32.2](https://github.com/koharu-rs/koharu/compare/0.32.1..0.32.2) - 2026-02-11

### 🐛 Bug Fixes

- Tauri updater password - ([3870dfa](https://github.com/koharu-rs/koharu/commit/3870dfa61c589e13fa5b073ad1116bb136f46171))


## [0.32.1](https://github.com/koharu-rs/koharu/compare/0.32.0..0.32.1) - 2026-02-11

### 🐛 Bug Fixes

- Add serde_json - ([5a25fdc](https://github.com/koharu-rs/koharu/commit/5a25fdcd53e2954aeb2e4c9f9033dc10ed67e857))


## [0.32.0](https://github.com/koharu-rs/koharu/compare/0.31.6..0.32.0) - 2026-02-11

### ⛰️  Features

- Tauri updater - ([cbb22e7](https://github.com/koharu-rs/koharu/commit/cbb22e7758c4d75b0120cedd2db593f6bcb78198))

### ⚙️ Miscellaneous Tasks

- Fix lint & build - ([ac11eeb](https://github.com/koharu-rs/koharu/commit/ac11eeb30523a50e4c7ae59afd88142fa8f87e74))


## [0.31.6](https://github.com/koharu-rs/koharu/compare/0.31.5..0.31.6) - 2026-02-11

### 🐛 Bug Fixes

- Windows release build - ([4aad5a5](https://github.com/koharu-rs/koharu/commit/4aad5a56383db15f60bb9682b680cb85d163c21a))


## [0.31.5](https://github.com/koharu-rs/koharu/compare/0.31.4..0.31.5) - 2026-02-11

### 🐛 Bug Fixes

- Tauri bundle config - ([5a53752](https://github.com/koharu-rs/koharu/commit/5a53752014afed65d421825cab255db92cf78a66))


## [0.31.4](https://github.com/koharu-rs/koharu/compare/0.31.3..0.31.4) - 2026-02-11

### 🐛 Bug Fixes

- Apple certificate - ([0b76382](https://github.com/koharu-rs/koharu/commit/0b7638275e9b1a760d535fc442bd9fa461ff67f2))


## [0.31.3](https://github.com/koharu-rs/koharu/compare/0.31.2..0.31.3) - 2026-02-11

### 🚜 Refactor

- Remove auto-update - ([35f2622](https://github.com/koharu-rs/koharu/commit/35f2622da098ec480365acc47a5e459814ed385f))


## [0.31.2](https://github.com/koharu-rs/koharu/compare/0.31.1..0.31.2) - 2026-02-11

### 🐛 Bug Fixes

- Linux release bundle - ([5ea500a](https://github.com/koharu-rs/koharu/commit/5ea500af877c391aeb07c9befd6fda943e255111))


## [0.31.1](https://github.com/koharu-rs/koharu/compare/0.31.0..0.31.1) - 2026-02-11

### 🐛 Bug Fixes

- Linux release build - ([804d1a6](https://github.com/koharu-rs/koharu/commit/804d1a65b415a82f6c3a5455823aeaed9e92858f))

### ⚙️ Miscellaneous Tasks

- Support linux - ([23c65a6](https://github.com/koharu-rs/koharu/commit/23c65a662ea9d39e8030a86d3a934cc8bd4d3788))


## [0.31.0](https://github.com/koharu-rs/koharu/compare/0.30.1..0.31.0) - 2026-02-08

### ⛰️  Features

- Websocket-based rpc - ([0304c5c](https://github.com/koharu-rs/koharu/commit/0304c5c1d4fc7769472065cefcf8fe42b2f497d0))

### 🐛 Bug Fixes

- Fix: patch cudarc to load cufft 12.x
Fix #169 - ([e09a2b2](https://github.com/koharu-rs/koharu/commit/e09a2b2d14e875763a756140d4c76194cf71e5b7))

### ⚙️ Miscellaneous Tasks

- Remove unused tower-http - ([40b84a0](https://github.com/koharu-rs/koharu/commit/40b84a097951ca510048253d3963b3ea368acab1))


## [0.30.1](https://github.com/koharu-rs/koharu/compare/0.30.0..0.30.1) - 2026-02-04

### 🐛 Bug Fixes

- Cuda missing header - ([ae317cc](https://github.com/koharu-rs/koharu/commit/ae317ccdf55007e5d4719cc36b1ac7aa2a7a296a))


## [0.30.0](https://github.com/koharu-rs/koharu/compare/0.29.0..0.30.0) - 2026-02-04

### ⛰️  Features

- Rust-based processing - ([df70fd2](https://github.com/koharu-rs/koharu/commit/df70fd259eaca3666de10c22ec63e7432693b3da))
- CUDA 13.1 - ([ff00dc2](https://github.com/koharu-rs/koharu/commit/ff00dc2925491d19896f6bf5e06a562a12c6c109))
- Download progress indicator - ([ce57af9](https://github.com/koharu-rs/koharu/commit/ce57af9d1ca7816f39736082472ed8d0d8a3f60b))

### 📚 Documentation

- Add contributors - ([dd6f3d6](https://github.com/koharu-rs/koharu/commit/dd6f3d6ddeeaca843492214216b6a02172938ba1))
- Add ja README - ([f14a0ee](https://github.com/koharu-rs/koharu/commit/f14a0eeff2a7182dbbaf559ede306bfbe071ce0a))

### ⚙️ Miscellaneous Tasks

- Make clippy happy - ([48e1c53](https://github.com/koharu-rs/koharu/commit/48e1c53ec7933aafb5e7554257c995a9bd392758))
- Remove unused settings - ([c48ed3b](https://github.com/koharu-rs/koharu/commit/c48ed3b4b3b80069d1e0868a0f1cf6fd079b6ff8))


## [0.29.0](https://github.com/koharu-rs/koharu/compare/0.28.0..0.29.0) - 2026-02-01

### ⛰️  Features

- Add color-picker component - ([45f804d](https://github.com/koharu-rs/koharu/commit/45f804d9c7ac4ea116200e8c8b47da64bb1e5e79))
- Unify components usage - ([75104d4](https://github.com/koharu-rs/koharu/commit/75104d45f1b9aeee666d83f179820a93b5047ba3))

### 🐛 Bug Fixes

- Use file system api - ([fa7607f](https://github.com/koharu-rs/koharu/commit/fa7607f3d50423773ebbf039b9a5da44e8c1f386))
- Make ui text not selectable - ([ec128e3](https://github.com/koharu-rs/koharu/commit/ec128e37e6d804654c11bc114e9224b44a6e7f0b))

### 🚜 Refactor

- Remove openai-compatible feature - ([8261e66](https://github.com/koharu-rs/koharu/commit/8261e66354afd1587d1dd0314126e87951791f3f))

### 📚 Documentation

- Add logo - ([b263cab](https://github.com/koharu-rs/koharu/commit/b263cab3056fcac25d560c12865711f2ffc1bede))

### ⚙️ Miscellaneous Tasks

- Remove logo - ([e19e2df](https://github.com/koharu-rs/koharu/commit/e19e2df29e8ae65e0557613d8fe9c2308eac30ef))
- Make indicator vertically align - ([5598069](https://github.com/koharu-rs/koharu/commit/5598069b8c682724b4f3e84f1de6b22f3915d59f))
- Update deps - ([cc19baa](https://github.com/koharu-rs/koharu/commit/cc19baa2553b8ff883ece7bfa965ff3750a407f5))
- Better i18n - ([ddef086](https://github.com/koharu-rs/koharu/commit/ddef086ac290f8f7cf28f4c5f2e55eb1cc69cf36))
- Make toolbar more attractive - ([4c67064](https://github.com/koharu-rs/koharu/commit/4c67064083173b7ad8038f511c44a1b36572cd43))
- Remove AGENTS.md - ([87b85bc](https://github.com/koharu-rs/koharu/commit/87b85bc1df9f23da92264d4826c195e58dfaa60f))
- Remove unused types - ([edf1142](https://github.com/koharu-rs/koharu/commit/edf1142b92c5126a672048edb73f43fc1ff2a1f4))


## [0.28.0](https://github.com/koharu-rs/koharu/compare/0.27.2..0.28.0) - 2026-02-01

### ⛰️  Features

- Custom titlebar - ([fa245d1](https://github.com/koharu-rs/koharu/commit/fa245d1a0e30b479f06d2af589bfe0cabfb71457))


## [0.27.2](https://github.com/koharu-rs/koharu/compare/0.27.1..0.27.2) - 2026-02-01

### 🐛 Bug Fixes

- Disable prefetch to make navigation work - ([c801192](https://github.com/koharu-rs/koharu/commit/c801192a0ee791f9b5c32645ccfa9e3a4905b788))
- Listen port lazy - ([e6957c0](https://github.com/koharu-rs/koharu/commit/e6957c012553bc54135d2fb6743f1853d1f600b8))
- Macos titlebar - ([c86f9aa](https://github.com/koharu-rs/koharu/commit/c86f9aa31c9f78c09e8d61e15f6c6d8907eef999))

### 🚜 Refactor

- Remove hf mirror - ([ae1698e](https://github.com/koharu-rs/koharu/commit/ae1698e33462374e83062c240a6ff498dfa5b8e0))
- Simplify app.rs - ([abb1961](https://github.com/koharu-rs/koharu/commit/abb1961bc95be39067a69ef189247f6cd8b5172a))
- Remove tauri http plugin - ([1c6c845](https://github.com/koharu-rs/koharu/commit/1c6c8454df0fe602cb3c845f96530ce411e76c5c))
- Remove macros - ([83849f7](https://github.com/koharu-rs/koharu/commit/83849f7a8a3908252d1b040c3dff471d0cbded31))

### ⚙️ Miscellaneous Tasks

- Add more context info - ([8aa7e38](https://github.com/koharu-rs/koharu/commit/8aa7e38e5827e9f2a9c39efd5b72f7f4b6acfdbf))
- Rename scripts - ([2eb84f3](https://github.com/koharu-rs/koharu/commit/2eb84f3b4085fa1f648d40cddb7c83c3e4e50467))


## [0.27.1](https://github.com/koharu-rs/koharu/compare/0.27.0..0.27.1) - 2026-01-27

### 🐛 Bug Fixes

- Use tauri based http - ([f82b376](https://github.com/koharu-rs/koharu/commit/f82b376c4b65fb21687fed59dc54a0bb441bcd69))

### ⚙️ Miscellaneous Tasks

- Change window size to 1024x768 - ([e57bf42](https://github.com/koharu-rs/koharu/commit/e57bf4221eb396d7de1170a33ef6b940b8248b72))


## [0.27.0](https://github.com/koharu-rs/koharu/compare/0.26.2..0.27.0) - 2026-01-27

### ⛰️  Features

- Add motion - ([c4ea493](https://github.com/koharu-rs/koharu/commit/c4ea493a85cc5dee4ff9f0af17921fe315b4ef2c))
- Redesign interface - ([67e5aff](https://github.com/koharu-rs/koharu/commit/67e5aff9691a43f0013de625a0172a8a5d731b98))
- Device info - ([cbe4597](https://github.com/koharu-rs/koharu/commit/cbe4597dcc222f25f0ce01bb0f6f51e545b34e52))
- About page - ([352166a](https://github.com/koharu-rs/koharu/commit/352166a57a3474b8572feec76ef87884afa4b722))
- Settings page & dark mode - ([c74f4fc](https://github.com/koharu-rs/koharu/commit/c74f4fc0fc2c2b18f3c5b5386509f907432e61d6))
- Use shadcn ui components - ([4221b2d](https://github.com/koharu-rs/koharu/commit/4221b2d337745927f0af89550b697cebf6bf1d3d))

### 🐛 Bug Fixes

- Status bar being hidden - ([f7ac35c](https://github.com/koharu-rs/koharu/commit/f7ac35cf1c50a5c68fc662726065314b769bdfca))
- Preview is stale - ([d8f48f9](https://github.com/koharu-rs/koharu/commit/d8f48f9afdbc1bc1e2f8ea3c553b05b119e2780a))
- Type error - ([e399363](https://github.com/koharu-rs/koharu/commit/e3993630c6959b7c5f2c519321a4b02700bd858f))
- Types mismatch - ([c5bbee6](https://github.com/koharu-rs/koharu/commit/c5bbee6e0b9a4afe3959c92413f7328ecb176434))
- Fix: crash when loading large images
Fixes #118 - ([8afb656](https://github.com/koharu-rs/koharu/commit/8afb65673af20fab1ffdd4ec5ffc5f03adaef1d7))
- Revert moe changes for candle - ([b70d9d2](https://github.com/koharu-rs/koharu/commit/b70d9d24b879901cd2d9b49f8997b5eea685de15))
- Patch ug - ([e8efb54](https://github.com/koharu-rs/koharu/commit/e8efb54ca174a49d6670bc19f7531b00c5ae0c2f))

### 🚜 Refactor

- I18n - ([c6a34d5](https://github.com/koharu-rs/koharu/commit/c6a34d575e01468258032d23eaa7106c00ab0391))
- Use single document view - ([4429015](https://github.com/koharu-rs/koharu/commit/4429015a9476bbf9de1c2df98343711f010181a1))
- Separate api.rs into endpoints.rs and server.rs - ([eb1018a](https://github.com/koharu-rs/koharu/commit/eb1018a1019ec3f452de3ecb0868b23e0c07dc9b))
- Introduce koharu-macros - ([bf2fa16](https://github.com/koharu-rs/koharu/commit/bf2fa1652e24ccc02ffeeb3bff95880bc7772bb8))
- Update API - ([37eca4f](https://github.com/koharu-rs/koharu/commit/37eca4fbe5fe6a98fd66b6c38351e3d1b7dda982))
- Use HTTP based API instead of Tauri commands - ([38d631e](https://github.com/koharu-rs/koharu/commit/38d631e441d9f6cb1ad1f0c9f0a2078d979a5c3a))
- Remove prefetch - ([27be8a1](https://github.com/koharu-rs/koharu/commit/27be8a1b0b23c5b8b25139c1d5df28cfb278ceee))
- Remove startup documents - ([926f467](https://github.com/koharu-rs/koharu/commit/926f4679e32df889d00bfc98e351dc0d9d72ea14))
- Create windows.rs - ([1148022](https://github.com/koharu-rs/koharu/commit/1148022b0dbff6beca339bbe09e2d4c18120a41f))
- Clean up embed - ([ce9280c](https://github.com/koharu-rs/koharu/commit/ce9280c27202c1fadc92b7382dfec6989f9e12df))

### 📚 Documentation

- Do not mention crs since it's buggy - ([ca1bcfa](https://github.com/koharu-rs/koharu/commit/ca1bcfa9951ded3de47c42680f76b7e9ce946910))
- Add CONTRIBUTING.md - ([445518d](https://github.com/koharu-rs/koharu/commit/445518deed0603af5d35c8c1184ac8001f199d9a))
- Remove mentioning 7z - ([d19b280](https://github.com/koharu-rs/koharu/commit/d19b2807f19dfa482cc84fae2306aed68ad20bab))

### ⚙️ Miscellaneous Tasks

- Remove unused deps - ([0945b5d](https://github.com/koharu-rs/koharu/commit/0945b5d2426dd3b60e18eef57cadcecef06b01ed))
- Remove unused dep - ([5516479](https://github.com/koharu-rs/koharu/commit/55164795ad8705c30742d46909cafd3d6822aaaa))
- Update deps - ([6942085](https://github.com/koharu-rs/koharu/commit/6942085bd9a1d6ff42e83c6be8c42ad7813224c4))
- Update frontend deps - ([4ec6b80](https://github.com/koharu-rs/koharu/commit/4ec6b80d9f90f0aa3a5cd2f0e907065ee32790f6))
- Make clippy happy - ([b86fcdc](https://github.com/koharu-rs/koharu/commit/b86fcdce0f09becd8f089aafdf6f78c4ebbcef77))
- Add AGENTS.md - ([91dc5cd](https://github.com/koharu-rs/koharu/commit/91dc5cd9f4aebae5d7ae4a4f026d6256514096e8))
- Update cudarc to 0.19.0 - ([b7f783d](https://github.com/koharu-rs/koharu/commit/b7f783d931506fcc1051e8eef143585937167e74))
- Remove unused deps - ([2ca38aa](https://github.com/koharu-rs/koharu/commit/2ca38aa269366d4117baf09666165fd74e963ad0))
- Add author fffonion - ([11941ae](https://github.com/koharu-rs/koharu/commit/11941aec5b13f730b53d97987b97b32ba00157f3))
- Update to candle 0.9.2 - ([51324a1](https://github.com/koharu-rs/koharu/commit/51324a17be06b47fe52d153ba611efceff290ee1))
- Make clippy happy - ([6426ad7](https://github.com/koharu-rs/koharu/commit/6426ad70c0503f16649dce6f7b646297c7ad91bd))
- Make clippy happy - ([0fe1803](https://github.com/koharu-rs/koharu/commit/0fe180320e46db90b2fe0c7de8dec104685be894))
- Add git-version - ([4e25aa7](https://github.com/koharu-rs/koharu/commit/4e25aa7962a8a682053f74004caafc93977ce455))


## [0.26.2](https://github.com/koharu-rs/koharu/compare/0.26.1..0.26.2) - 2026-01-21

### ⚙️ Miscellaneous Tasks

- Setup dotnet 9.0.x for macos - ([03d4fbc](https://github.com/koharu-rs/koharu/commit/03d4fbc2d7e93bdb127f7fc4d6474987cd51a08b))


## [0.26.1](https://github.com/koharu-rs/koharu/compare/0.26.0..0.26.1) - 2026-01-20

### ⚙️ Miscellaneous Tasks

- Setup dotnet - ([0d182d9](https://github.com/koharu-rs/koharu/commit/0d182d907a3f4fb0ebf0ce255cd20ba891269615))


## [0.26.0](https://github.com/koharu-rs/koharu/compare/0.25.4..0.26.0) - 2026-01-20

### ⛰️  Features

- Display release notes - ([cd7ab24](https://github.com/koharu-rs/koharu/commit/cd7ab24710ea8325dc9b4f474c320cb53dac4234))

### 🐛 Bug Fixes

- Pin cudnn version - ([ea64339](https://github.com/koharu-rs/koharu/commit/ea643396181a5328fb81607e183da2792b7cb6e3))
- Select default fonts based on OS and locale - ([f259e37](https://github.com/koharu-rs/koharu/commit/f259e37db76a3212018f8accaf07f41258a55829))
- Show release notes from markdown source - ([3ef1e1a](https://github.com/koharu-rs/koharu/commit/3ef1e1a7b33602483420158d5074010fc0b62f94))
- Enable ansi color mode on the debug console too - ([91145c1](https://github.com/koharu-rs/koharu/commit/91145c1b3e5408871809e2e71ee90ce5bca457a2))

### ⚙️ Miscellaneous Tasks

- Cargo update dependencies - ([90fc5a4](https://github.com/koharu-rs/koharu/commit/90fc5a45ade1927356b9f1b1da5e8e0f868a8ffe))
- Clarifying ml in readme - ([efe2fca](https://github.com/koharu-rs/koharu/commit/efe2fca9a6407558c3c3e6972dc1011292af0eaf))
- Update dependencies - ([f760621](https://github.com/koharu-rs/koharu/commit/f76062162f50b56c2be60e772f38a27863c4b8ef))
- Improve dev performance - ([0bc56ed](https://github.com/koharu-rs/koharu/commit/0bc56edd3dd6178696be414a8a7d78655d7c80b2))


## [0.25.4](https://github.com/koharu-rs/koharu/compare/0.25.3..0.25.4) - 2025-12-24

### ⚙️ Miscellaneous Tasks

- Bundle release notes in velopack - ([428b140](https://github.com/koharu-rs/koharu/commit/428b140e39fd51c4a314d13fd44bab38cbb0176e))
- Add release notes - ([c215017](https://github.com/koharu-rs/koharu/commit/c21501702a8a69ef23cf3649c1f2a309e061dd53))


## [0.25.2](https://github.com/koharu-rs/koharu/compare/0.25.1..0.25.2) - 2025-12-24

### 🐛 Bug Fixes

- Font fallbacks ([#115](https://github.com/koharu-rs/koharu/issues/115)) - ([af2ab38](https://github.com/koharu-rs/koharu/commit/af2ab388f9c26f71377da3b1a4f12125c9d73c3f))
- Lint happier - ([6f08d28](https://github.com/koharu-rs/koharu/commit/6f08d289967fd4b0093c5c989ee2a68cfc844170))

### ⚙️ Miscellaneous Tasks

- Add benchmark for renderer - ([a78fb20](https://github.com/koharu-rs/koharu/commit/a78fb20e515b3c21942d28c0f837f6e8bac57261))


## [0.25.1](https://github.com/koharu-rs/koharu/compare/0.25.0..0.25.1) - 2025-12-23

### 🐛 Bug Fixes

- Adjust tooltip - ([12feab7](https://github.com/koharu-rs/koharu/commit/12feab75697040efb15f0db0ab054690a36f3c2a))
- Rebase error - ([444858b](https://github.com/koharu-rs/koharu/commit/444858b0b13de8357be6c75cc2eae57c956652cc))

### 📚 Documentation

- Update readme - ([81646f8](https://github.com/koharu-rs/koharu/commit/81646f8ff8872fc337ca47aa78b46de446f9ee2d))


## [0.25.0](https://github.com/koharu-rs/koharu/compare/0.24.0..0.25.0) - 2025-12-23

### ⛰️  Features

- Add comic read script API - ([57ed7f5](https://github.com/koharu-rs/koharu/commit/57ed7f5fce7efc6cd1b3c139c3b4ea56211b6423))

### 🐛 Bug Fixes

- Crs api load llm on first request - ([77c26b3](https://github.com/koharu-rs/koharu/commit/77c26b3fb0f43686836043c2ef265379bf833fde))
- Lint - ([80878ee](https://github.com/koharu-rs/koharu/commit/80878eecbb071fe881df91a85fbf65d85c59520a))

### ⚙️ Miscellaneous Tasks

- Reorganize code - ([7ac87c9](https://github.com/koharu-rs/koharu/commit/7ac87c90735a5bf9a3397384c6bc69772973bf0f))


## [0.24.0](https://github.com/koharu-rs/koharu/compare/0.23.1..0.24.0) - 2025-12-23

### ⛰️  Features

- Add headless mode to be used in browser - ([57b1bc5](https://github.com/koharu-rs/koharu/commit/57b1bc5fe1650e36c1fb20661aad9aa7f12e7e79))

### 🐛 Bug Fixes

- Correct image layer - ([6f30121](https://github.com/koharu-rs/koharu/commit/6f3012167dde2d6b9d9209b36b423b94c801de84))


## [0.23.1](https://github.com/koharu-rs/koharu/compare/0.23.0..0.23.1) - 2025-12-22

### 🐛 Bug Fixes

- Smaller color input button - ([dd4675e](https://github.com/koharu-rs/koharu/commit/dd4675e9450c7ce870f54c838adbcdad00587696))
- Render brush - ([6907bd4](https://github.com/koharu-rs/koharu/commit/6907bd495d0dd80076f740059fcdd9b027090055))


## [0.23.0](https://github.com/koharu-rs/koharu/compare/0.22.0..0.23.0) - 2025-12-22

### ⛰️  Features

- Drag and zoom - ([857ddfb](https://github.com/koharu-rs/koharu/commit/857ddfb85cbc78384c3a256dadcfe79dd89fc912))
- Color brush and erasor - ([47432e5](https://github.com/koharu-rs/koharu/commit/47432e50fb7d669efb340ced2266c2e558f8c439))
- Smoother image transition - ([cac5378](https://github.com/koharu-rs/koharu/commit/cac5378e268e50f2f780cea446128106b8b0edbc))
- Inpaint brush and erasor - ([c0fc0c6](https://github.com/koharu-rs/koharu/commit/c0fc0c6d33ca0a99886beec890d305f3201ed1c7))

### 🐛 Bug Fixes

- More greedy partial inpaint for text block change - ([c35f6c4](https://github.com/koharu-rs/koharu/commit/c35f6c4776a8c180582c568cdd58914d4c1b3060))
- Add non-null assertion for segment - ([2ffb7c7](https://github.com/koharu-rs/koharu/commit/2ffb7c7b66b3ace55db1e1becf3c67c6028fa796))
- Clippy happy - ([5922ec0](https://github.com/koharu-rs/koharu/commit/5922ec0481db458f90548b349bbcf90c96404bbe))

### ⚡ Performance

- Reduce unused partial inpaint - ([8cbdf3f](https://github.com/koharu-rs/koharu/commit/8cbdf3fd9442e34d913a6d88a68e3c597a35875c))
- Partial update mask - ([4c0c7bf](https://github.com/koharu-rs/koharu/commit/4c0c7bf15f95440e718c295cbb2d8646ef531181))

### ⚙️ Miscellaneous Tasks

- Align code style - ([6c13daf](https://github.com/koharu-rs/koharu/commit/6c13daf4ac8a82ba753192bffb5bf9e100ecfda9))
- Update dependencies - ([8a577d8](https://github.com/koharu-rs/koharu/commit/8a577d88af060b66e7deddaf48dd71fe26edbcc2))
- Do not cache cargo targets - ([5a3b224](https://github.com/koharu-rs/koharu/commit/5a3b224c0558555230981065b08ea6c98f599ef1))


## [0.22.0](https://github.com/koharu-rs/koharu/compare/0.21.0..0.22.0) - 2025-12-21

### ⛰️  Features

- Block font and color - ([c1b2ef3](https://github.com/koharu-rs/koharu/commit/c1b2ef33d451a659429ed28c83b9e18e9e435eba))
- Add some text shader styles - ([7ee49eb](https://github.com/koharu-rs/koharu/commit/7ee49eb2d0570da601d95d96931504d661571c74))
- Wgpu renderer ([#105](https://github.com/koharu-rs/koharu/issues/105)) - ([2ff2c7f](https://github.com/koharu-rs/koharu/commit/2ff2c7f9aee185d581bcf8720a76037caa1d4db9))
- Add openai endpoint support - ([074d570](https://github.com/koharu-rs/koharu/commit/074d570de6204231856d978eadf47ff390e55cf1))

### 🐛 Bug Fixes

- Wgpu renderer minor issues - ([8480c6c](https://github.com/koharu-rs/koharu/commit/8480c6ce9effea37dd1f21b328e2f8b16ac60b15))
- Integration tests - ([98bf9e6](https://github.com/koharu-rs/koharu/commit/98bf9e65a3206d0373646caeb7eb07a46a580c09))
- Add missing ui/components/ResizableSidebar.tsx - ([4cb959f](https://github.com/koharu-rs/koharu/commit/4cb959f588221eed2f87aef3792b75e612afd02a))
- Activity bubble animation and per operation sub title - ([293dfcb](https://github.com/koharu-rs/koharu/commit/293dfcb7224f2df7357d494b834612c8917a7b44))

### 📚 Documentation

- Cleanup per-crate docs - ([d860703](https://github.com/koharu-rs/koharu/commit/d8607036c9794cf7792f97aeea6df1d02b69e648))

### 🧪 Testing

- Yolo ignore tests - ([dec2e05](https://github.com/koharu-rs/koharu/commit/dec2e056606156f8387df574634fb6ab530ede2b))
- Ignore dylib tests - ([01a7cff](https://github.com/koharu-rs/koharu/commit/01a7cffc33c5f4c330a381c712bf79f92dcc6bf5))

### ⚙️ Miscellaneous Tasks

- Make clippy happy - ([c570630](https://github.com/koharu-rs/koharu/commit/c5706305f7f3590693df1581bc5a1fdcaa4df858))
- Hide debug window - ([341c853](https://github.com/koharu-rs/koharu/commit/341c853dd553a97515bc11c5e39bd18ac22d0f9b))
- Update ui dependencies - ([7f4771c](https://github.com/koharu-rs/koharu/commit/7f4771c4550c60f334346efaaed5145acd8cbaa6))
- Mark rendering integration tests as ignored due to lack of fonts - ([83a06fd](https://github.com/koharu-rs/koharu/commit/83a06fd234ce2820c7cd4f975e396f3593bfdecb))
- Update dependencies - ([96f59da](https://github.com/koharu-rs/koharu/commit/96f59da49eacbb19714b75283cc9a5f62493277d))
- Use format mode - ([90da89c](https://github.com/koharu-rs/koharu/commit/90da89c530bfab7973337b1d894e3a8e9fa54e39))
- Remove unused deppendencies - ([353cf69](https://github.com/koharu-rs/koharu/commit/353cf693a42e743279b38aa0bcc365cf27712821))

### Fieat

- Resizable navigator and panels - ([6da24a6](https://github.com/koharu-rs/koharu/commit/6da24a63a1de6b1e34b9a0bc275e5c3c0ffb8348))


## [0.21.0](https://github.com/koharu-rs/koharu/compare/0.20.0..0.21.0) - 2025-12-19

### ⛰️  Features

- Multi lang llm translate - ([8961779](https://github.com/koharu-rs/koharu/commit/8961779084a31e979210e273987124b61a35c79b))

### ⚙️ Miscellaneous Tasks

- Bundled pack portable - ([7f43570](https://github.com/koharu-rs/koharu/commit/7f43570e75952e37fbb8d31349863a7a7064bfdd))
- Simplify bubble logic - ([43512d2](https://github.com/koharu-rs/koharu/commit/43512d2b38678133e6169501ce1616eb110741da))


## [0.20.0](https://github.com/koharu-rs/koharu/compare/0.19.0..0.20.0) - 2025-12-18

### ⛰️  Features

- Double click or CLI to open a file - ([e02db8f](https://github.com/koharu-rs/koharu/commit/e02db8f84728bde647cac3c70a0e21d04433d04c))


## [0.19.0](https://github.com/koharu-rs/koharu/compare/0.18.0..0.19.0) - 2025-12-18

### ⛰️  Features

- Operation bubble and cancellable batch - ([86a1d59](https://github.com/koharu-rs/koharu/commit/86a1d591090e106df73b9eded6f2fca52a6f06bb))
- Async update check - ([136f374](https://github.com/koharu-rs/koharu/commit/136f3748e60913e2d5933c880a51c42b1c4842be))
- .khr file association on windows - ([7e90a7d](https://github.com/koharu-rs/koharu/commit/7e90a7df35e4cb87de70c552d965610ff94399e3))
- Show version number - ([13bb974](https://github.com/koharu-rs/koharu/commit/13bb974340e58c832111d6fc70dd307103e32e21))
- Save and load projects - ([20fc1b9](https://github.com/koharu-rs/koharu/commit/20fc1b9aeaed38e7c0205d55240e56e257fddeee))
- Save and load projects - ([c5624ea](https://github.com/koharu-rs/koharu/commit/c5624eaa5d084583b2429748dde75e24497b9c34))
- Wysiwyg canvas - ([d9289a5](https://github.com/koharu-rs/koharu/commit/d9289a5b2c3012b2032d5c51651cefe1659124de))
- Add hunyuan to translate more languages - ([b0c2df7](https://github.com/koharu-rs/koharu/commit/b0c2df70e3792451e8f62f333fc8142e72ea6921))

### 🐛 Bug Fixes

- Add a textBlockSyncer to avoid block on mutex - ([fd59dea](https://github.com/koharu-rs/koharu/commit/fd59dea525d6643414a3b82afbf74163d24599f1))
- Cargo happy - ([2c89173](https://github.com/koharu-rs/koharu/commit/2c89173f642d9bcd88a6cc6899ec4713d8709907))
- Dom text layer bug - ([6e4e406](https://github.com/koharu-rs/koharu/commit/6e4e4061ec6236a94e956322814590c8e785af06))
- Stroke and font color normalization - ([d9f4e0a](https://github.com/koharu-rs/koharu/commit/d9f4e0a3ae0733ec38e07062c217ef7bd0bcc65c))

### 🚜 Refactor

- New renderer ([#99](https://github.com/koharu-rs/koharu/issues/99)) - ([2367f9b](https://github.com/koharu-rs/koharu/commit/2367f9bbbd1d50a8ee9b25c5c545a606841126cf))

### 📚 Documentation

- Change demo image - ([14f9c43](https://github.com/koharu-rs/koharu/commit/14f9c435e7b4275054339a0ee2173efe64fb06a4))

### ⚡ Performance

- Improve renderer performance - ([674654b](https://github.com/koharu-rs/koharu/commit/674654b7be147767c85c74f380e273433a6af5f9))

### ⚙️ Miscellaneous Tasks

- Use workspace Cargo - ([0425648](https://github.com/koharu-rs/koharu/commit/04256480968974abca7884fa7eb50bc42b610edd))
- Clippy happier - ([fd1b29c](https://github.com/koharu-rs/koharu/commit/fd1b29c0b49aec9624b0e542f5de776049541abd))


## [0.18.0](https://github.com/koharu-rs/koharu/compare/0.17.0..0.18.0) - 2025-12-16

### ⛰️  Features

- Renderer to clamp near black - ([c7b1be3](https://github.com/koharu-rs/koharu/commit/c7b1be35713e40ad85525ffd768db2c4b811806f))
- Auto choose color and stroke - ([7f3c281](https://github.com/koharu-rs/koharu/commit/7f3c28150849da69f7d7ef35ed8fad81512d529c))
- Font detection using yuzumaker.FontDetection - ([c3f09fb](https://github.com/koharu-rs/koharu/commit/c3f09fb59bb65a22698deb705b1297dca2313f35))
- Google fonts - ([9f23d62](https://github.com/koharu-rs/koharu/commit/9f23d62c9e998d12020ea4c72da4021f6720b0dc))
- Reimplement load tokenizer from gguf - ([dae7821](https://github.com/koharu-rs/koharu/commit/dae78211d014afeff0dc08fd958ac73acb6fa4d4))

### 🐛 Bug Fixes

- Remove stroke auto color, keep font auto color - ([2cb0a4e](https://github.com/koharu-rs/koharu/commit/2cb0a4ede31a8822b5e4bde492346d5a1c57e3b8))
- Add font detect test - ([a26e623](https://github.com/koharu-rs/koharu/commit/a26e623c85fa653c4131c1b40bd1e09e2ca852f6))
- Close bigger holes in ctd - ([2e079c4](https://github.com/koharu-rs/koharu/commit/2e079c4ea93ff592758bcb6f971c6f1f00136d56))
- Clippy happy - ([5ffa16c](https://github.com/koharu-rs/koharu/commit/5ffa16c4d12556459f5e8cafa4739beea3a59935))
- Windows to search system32 for DLLs too - ([23b5c01](https://github.com/koharu-rs/koharu/commit/23b5c01357dca7408504205da19a6dd92c31921c))
- Layout CJK and English at same time in horizontal view - ([0122d45](https://github.com/koharu-rs/koharu/commit/0122d453f0f4fc2cb8af548ccb4000979a0281dd))
- Avoid conflict with existing dlls on windows - ([be28837](https://github.com/koharu-rs/koharu/commit/be28837811df9eeacb9f6aa590cf0543261b0c5e))
- Llm test running locally - ([220ec14](https://github.com/koharu-rs/koharu/commit/220ec14702436c88aba77a02017ddeecb5de5d31))

### 🧪 Testing

- Add vertical CJK layout test - ([5401b5b](https://github.com/koharu-rs/koharu/commit/5401b5b02433115e928a77d6f28d9e9d7c2953f0))
- Add layout line wrapping test - ([e386370](https://github.com/koharu-rs/koharu/commit/e38637099c437bf959962f99af927e9f1f3404b2))
- Use google fonts - ([869d828](https://github.com/koharu-rs/koharu/commit/869d8288f1b91cf501bb57c20cbacfd8df108a4b))
- Fix tests - ([cfd7625](https://github.com/koharu-rs/koharu/commit/cfd762509a262666d590fabb9f5df7dea6ddddd8))

### ⚙️ Miscellaneous Tasks

- Remove unused import in koharu-renderer - ([92e8db6](https://github.com/koharu-rs/koharu/commit/92e8db64620421d43957f7ffd5f4831d7d3db926))
- Add layout tests - ([9070fe5](https://github.com/koharu-rs/koharu/commit/9070fe548bace04fa619028ed7b136aab2dd54d0))
- Remove unnessary conditional deps - ([7e02624](https://github.com/koharu-rs/koharu/commit/7e02624ec2ff247ea57b6f1b3d11aeabd8c630bf))
- Only create span when cache is not valid - ([210e1c8](https://github.com/koharu-rs/koharu/commit/210e1c8518dc024a250ecfc107669be0460e18a0))
- Make clippy happy - ([3928a51](https://github.com/koharu-rs/koharu/commit/3928a51b63cfaf4b1d3b11f92d12eeec44d45cc6))
- Remove reviewdog - ([4efdf54](https://github.com/koharu-rs/koharu/commit/4efdf54eb4791f68542318076681e3aa4b9beb35))
- Add ignore annotation for llm test requiring large model downloads - ([ffbc3d8](https://github.com/koharu-rs/koharu/commit/ffbc3d84078205ca92c58986092f7e797fc6f699))
- Update cargo clippy command to treat warnings as errors - ([3bb25b1](https://github.com/koharu-rs/koharu/commit/3bb25b14f3e0c4eab1299da105084ec036a0e9db))


## [0.17.0](https://github.com/koharu-rs/koharu/compare/0.16.0..0.17.0) - 2025-12-14

### ⛰️  Features

- Load tokenizer from gguf - ([3f5a285](https://github.com/koharu-rs/koharu/commit/3f5a28503165613c3c8fbacfc6029e024d2f3d12))

### 🐛 Bug Fixes

- Llm template should add generation prompt - ([b5cd3e3](https://github.com/koharu-rs/koharu/commit/b5cd3e3771c4d322c11608526d871bd9f21f7019))


## [0.16.0](https://github.com/koharu-rs/koharu/compare/0.15.0..0.16.0) - 2025-12-14

### ⛰️  Features

- Normalize font sizes - ([626d06b](https://github.com/koharu-rs/koharu/commit/626d06b1e3ce964e95a42511036b4804a85033d3))
- Predict word wrap in horizontal layout - ([d5b8a45](https://github.com/koharu-rs/koharu/commit/d5b8a452fbf1c9feb4782eda5bda12ef842c3401))
- Add cpu only mode - ([125da9f](https://github.com/koharu-rs/koharu/commit/125da9f46b847dc24264a26c59f28d229636d20e))

### 🐛 Bug Fixes

- Vntl incorrect template - ([dc4d69e](https://github.com/koharu-rs/koharu/commit/dc4d69efeaf0a6f4f4ff784026b66c45725542f7))
- Use cfg target_os in Cargo.toml - ([49b3e4e](https://github.com/koharu-rs/koharu/commit/49b3e4e2a046d40282ddf8af5fed77ec6ef8b281))
- Better compatiblity with windows conhost - ([6539560](https://github.com/koharu-rs/koharu/commit/65395601e27120178abf03d6dba0cff3efe83163))
- Unload llm on change - ([4e2fd99](https://github.com/koharu-rs/koharu/commit/4e2fd996b37e40285dcceb98e0da9ed525a8167a))
- Cpu only mode ctd and model sorting - ([b8a1e71](https://github.com/koharu-rs/koharu/commit/b8a1e71b1de8922aa95293f9c01a43c98acac7e0))

### ⚡ Performance

- Speed up metal fft - ([7308b92](https://github.com/koharu-rs/koharu/commit/7308b9294f68950cee6e638b4deb9db13f45943f))
- Batch inference for manga-ocr - ([6ce8023](https://github.com/koharu-rs/koharu/commit/6ce8023515fbb86061348e54af3557039f03c7cb))

### 🧪 Testing

- Add ctd integration test - ([9f85981](https://github.com/koharu-rs/koharu/commit/9f859815868b642c11f0421742bdf5fc96d52bfc))

### ⚙️ Miscellaneous Tasks

- Add cargo tests ([#89](https://github.com/koharu-rs/koharu/issues/89)) - ([693bf07](https://github.com/koharu-rs/koharu/commit/693bf07f9a740d86c141c810dc9b5c3e67c68ed8))
- Add reviewdog - ([f5e5f0c](https://github.com/koharu-rs/koharu/commit/f5e5f0c1f0ef4fda449cbba36da63fa4ef83f650))
- Add husky & lint-staged - ([9f30041](https://github.com/koharu-rs/koharu/commit/9f30041295d8229dede2aed55a128c9f877cb847))
- Make clippy happy again - ([496bb37](https://github.com/koharu-rs/koharu/commit/496bb37154c5d604590f124bd88c97bfa9f79d79))
- Fix linter - ([0ad3375](https://github.com/koharu-rs/koharu/commit/0ad33751f4f5b4f90312da23caa792db3e9ea60d))
- Make clippy happy - ([259e52a](https://github.com/koharu-rs/koharu/commit/259e52acdea3a9bc9b427c09ce2e2a8996a89454))
- Add linter - ([eee6250](https://github.com/koharu-rs/koharu/commit/eee6250de2cf2cf8ef30257d5b3dde639e1f9f0e))
- Remove unused deps - ([511e080](https://github.com/koharu-rs/koharu/commit/511e080a8d75ad66485cc17a5168e0693860bfe8))
- Switch to cudarc 0.18.2 - ([32da9bb](https://github.com/koharu-rs/koharu/commit/32da9bb48e22f50ba7dbb8f4cd73315a36efc015))


## [0.15.0](https://github.com/koharu-rs/koharu/compare/0.14.5..0.15.0) - 2025-12-11

### 🐛 Bug Fixes

- Add top level tracing and mark others as debug - ([a5eb2d0](https://github.com/koharu-rs/koharu/commit/a5eb2d0461351a869a1fdca7689063892835d3a6))

### 🚜 Refactor

- Move fft to seperate files - ([b0d3986](https://github.com/koharu-rs/koharu/commit/b0d3986ba3884ed3defaae99e17eb1213a3db4d3))

### ⚡ Performance

- Cache cufft plan - ([4aa74ba](https://github.com/koharu-rs/koharu/commit/4aa74ba78f2eba9ba04a5376fdc9f6fcb2823143))

### ⚙️ Miscellaneous Tasks

- Format lama code with LF - ([a399564](https://github.com/koharu-rs/koharu/commit/a399564f297da75a0072893b7e5617c14ea05387))


## [0.14.5](https://github.com/koharu-rs/koharu/compare/0.14.3..0.14.5) - 2025-12-11

### 🐛 Bug Fixes

- Sakura-1.5b-qwen2.5-v1.0 incorrect eos_token_id - ([e10c8ec](https://github.com/koharu-rs/koharu/commit/e10c8eca933c167cac457519698346ddcad45c00))
- Remove unused deserialize - ([8d4a00e](https://github.com/koharu-rs/koharu/commit/8d4a00e8c1805e99f0681cf408adfb571adaffc4))
- Format code and llm example - ([f9ac15c](https://github.com/koharu-rs/koharu/commit/f9ac15c030af2044fae9077f58b2b934687032c5))
- Use templates from gguf file - ([b78f870](https://github.com/koharu-rs/koharu/commit/b78f8703272e83019abf83cfe0f3b2e144774a22))

### 📚 Documentation

- Update changelog - ([ee60acf](https://github.com/koharu-rs/koharu/commit/ee60acf993c0b6d2538028fc73c1cec239658761))

### ⚙️ Miscellaneous Tasks

- Remove unwrap - ([2be6f04](https://github.com/koharu-rs/koharu/commit/2be6f044bdcaf03fa0d78298f9497750a335b8e7))


## [0.14.3](https://github.com/koharu-rs/koharu/compare/0.14.2..0.14.3) - 2025-12-11

### 🐛 Bug Fixes

- Support non-nvidia gpu on windows - ([f942a38](https://github.com/koharu-rs/koharu/commit/f942a3834b0083c85c2ba794d273ed7c7b42a384))

### 📚 Documentation

- Add changelog.md - ([01c8788](https://github.com/koharu-rs/koharu/commit/01c87887cdacd6204efd9bde1e991fb12dc601e9))

### ⚙️ Miscellaneous Tasks

- Do not publish crates - ([80c5ce3](https://github.com/koharu-rs/koharu/commit/80c5ce36c83e0d20fe0d5125360f8293f0c3358e))
- Add release-please - ([f5f6d03](https://github.com/koharu-rs/koharu/commit/f5f6d0302864ceb2d250fe73352683c9e467db90))

### Release

- 0.14.3 - ([71dbaf4](https://github.com/koharu-rs/koharu/commit/71dbaf474bd9b8951ef00789ec417448dd6168b1))


## [0.14.2](https://github.com/koharu-rs/koharu/compare/0.14.1..0.14.2) - 2025-12-11

### 🐛 Bug Fixes

- Fix: llm markers
close #65 - ([f3039b6](https://github.com/koharu-rs/koharu/commit/f3039b64ff45f18b2cc550c2a8737d8f56f4efb8))

### Release

- 0.14.2 - ([60778d6](https://github.com/koharu-rs/koharu/commit/60778d60db89e9e8b8624fcf828720478e44c533))


## [0.14.1](https://github.com/koharu-rs/koharu/compare/0.14.0..0.14.1) - 2025-12-10

### 🐛 Bug Fixes

- Macos to use local data dir - ([1c910d3](https://github.com/koharu-rs/koharu/commit/1c910d31693c8007e558b729909db0281bcfa324))

### Release

- 0.14.1 - ([3396619](https://github.com/koharu-rs/koharu/commit/3396619fde1acf62e6644392fc0b75ce3fd169d8))


## [0.14.0](https://github.com/koharu-rs/koharu/compare/0.13.1..0.14.0) - 2025-12-09

### ⛰️  Features

- Translate single textblock - ([f1bbd23](https://github.com/koharu-rs/koharu/commit/f1bbd2313bffc28a34c841e90e5820a349b31537))
- Delete and backspace key can delete text blocks - ([51eb001](https://github.com/koharu-rs/koharu/commit/51eb0015cb6305b2a15724c142b9f5f13bc72edf))
- I18n - ([06879d6](https://github.com/koharu-rs/koharu/commit/06879d607fa07ae9ae171d67dafb6aff7bfab6dc))

### 🐛 Bug Fixes

- Unable to add textblocks - ([f52c608](https://github.com/koharu-rs/koharu/commit/f52c6089cad5dd59b0f06d73fac6660272bb578f))
- Llm idle i18n - ([ff98cd9](https://github.com/koharu-rs/koharu/commit/ff98cd928943fa330d2484da801fcbb37848ca5b))
- Menbar overlay - ([5a1b50f](https://github.com/koharu-rs/koharu/commit/5a1b50f644957ebbe81f7c3973e9dddbcc11231f))
- Try to make lfm2 output better results - ([90dd883](https://github.com/koharu-rs/koharu/commit/90dd883cf85a4c676644b4f65f5936d85d0ac21b))
- Set progress message is not awaited - ([9a9949f](https://github.com/koharu-rs/koharu/commit/9a9949f3c0dc79e8e2e024d7ce4ccf2e3a90eca9))

### 📚 Documentation

- Fix broken words - ([4f30a52](https://github.com/koharu-rs/koharu/commit/4f30a524323ccd0feedc9fe4e47d62d1f165b3e5))

### ⚙️ Miscellaneous Tasks

- Add version to cli - ([907e996](https://github.com/koharu-rs/koharu/commit/907e996bfe68a23b15df8b682795b3ce82faf849))

### Release

- 0.14.0 - ([8ce0bc7](https://github.com/koharu-rs/koharu/commit/8ce0bc7669a4a71c6204f8aa976217e7235126f8))


## [0.13.1](https://github.com/koharu-rs/koharu/compare/0.13.0..0.13.1) - 2025-12-09

### ⛰️  Features

- Lfm2 iterration 2 - ([69b15b5](https://github.com/koharu-rs/koharu/commit/69b15b5e00c398db29a5df9f5145d9e9a2433d18))

### 🐛 Bug Fixes

- Prefer to use huggingface.co since hf-mirror is unstable - ([c4424ee](https://github.com/koharu-rs/koharu/commit/c4424eef03f4ab2a82dcb6e2b9d3d8b935258fa3))
- Lfm2 remove extra debugging code - ([7d907a8](https://github.com/koharu-rs/koharu/commit/7d907a8f5bba68ca508f7b4d9b5603b23c634d21))

### 📚 Documentation

- Update readme on llm - ([9dacce7](https://github.com/koharu-rs/koharu/commit/9dacce759dae94be21380b332762538c72f05b5e))

### ⚙️ Miscellaneous Tasks

- Cleanup tracing logs - ([5635f4f](https://github.com/koharu-rs/koharu/commit/5635f4f0b01bd170f50ca237b48620e7dc0a3bd4))

### Release

- 0.13.1 - ([5b822cf](https://github.com/koharu-rs/koharu/commit/5b822cf82ac73f3fc6e678d5d4399333df53b578))


## [0.13.0](https://github.com/koharu-rs/koharu/compare/0.12.1..0.13.0) - 2025-12-08

### ⛰️  Features

- Add experimental smaller model support - ([c929422](https://github.com/koharu-rs/koharu/commit/c929422e79bb7d844dfd34940903ec4203452a66))
- Lfm2 iterration 1 - ([b3237f1](https://github.com/koharu-rs/koharu/commit/b3237f1315f8c3d0ad9b1c5bdc3c05ee381ffd30))
- Add task bar progress bar - ([46158ea](https://github.com/koharu-rs/koharu/commit/46158eaa2370badd6ec1b47c6da5c079a883605d))

### 🐛 Bug Fixes

- Correct llm loading status - ([684c168](https://github.com/koharu-rs/koharu/commit/684c16866e2ceddae528015d023c406054c3fe68))
- Sort llm - ([6fd3db6](https://github.com/koharu-rs/koharu/commit/6fd3db63f415b5ca03065989db4c1ec3bd22f7bb))

### Release

- 0.13.0 - ([1368a80](https://github.com/koharu-rs/koharu/commit/1368a8007784de2f6308eb37e8c00b2ed9014a57))


## [0.12.1](https://github.com/koharu-rs/koharu/compare/0.12.0..0.12.1) - 2025-12-07

### ⛰️  Features

- Add cli mode & download only - ([bfce290](https://github.com/koharu-rs/koharu/commit/bfce2902417630be8dabd1e4e5555e0ea1b9613f))

### 🐛 Bug Fixes

- Hf hub download also uses cache location - ([78f84cf](https://github.com/koharu-rs/koharu/commit/78f84cf60085d9e8b9a53bde569235fd8d7ae10b))

### 🚜 Refactor

- Re-introduce koharu-core - ([db71712](https://github.com/koharu-rs/koharu/commit/db7171258096ec0dc7e454fb7f8347147a4bc79a))

### ⚙️ Miscellaneous Tasks

- Skip preloading llm models - ([fc53896](https://github.com/koharu-rs/koharu/commit/fc53896126b2df90988c77ee9d10ab103d11a37c))
- Add tracing logs for download - ([b778fd1](https://github.com/koharu-rs/koharu/commit/b778fd198db642b13141a65c1ee490b68a6975b7))
- Install nvcc and upload artifacts - ([e4388b3](https://github.com/koharu-rs/koharu/commit/e4388b3140d349cece103a3a28bc707de72bb718))
- Speed up cuda install - ([01e2a42](https://github.com/koharu-rs/koharu/commit/01e2a427a8c3fba3f1f2d703f8092bf1f7b0e2f5))

### Cd

- Upload correct artifact - ([68970b0](https://github.com/koharu-rs/koharu/commit/68970b01bc533f24b589478960237004413f4bf2))
- Reduce bundled file size - ([74781fe](https://github.com/koharu-rs/koharu/commit/74781fe9cba93a09c619f1cfc51d33c70fceba05))
- Create bundle archive for windows - ([5b3128e](https://github.com/koharu-rs/koharu/commit/5b3128e676b318797cff2cd01ff07235f27e7b6c))

### Release

- 0.12.1 - ([96e6059](https://github.com/koharu-rs/koharu/commit/96e60593866099c9c45eb8395d42f260a67c6b41))


## [0.12.0](https://github.com/koharu-rs/koharu/compare/0.11.0..0.12.0) - 2025-12-06

### ⛰️  Features

- Add hf mirror - ([9ddaa43](https://github.com/koharu-rs/koharu/commit/9ddaa43414ff75bd633e6d209a9b425ca0a98566))
- Select pypi mirror - ([8ca464d](https://github.com/koharu-rs/koharu/commit/8ca464dc42d98adbfb5cd14a283158bcb44f6915))

### 🐛 Bug Fixes

- Portable mode libs and models location - ([e82d5bc](https://github.com/koharu-rs/koharu/commit/e82d5bc9464684e7192e35781fa5d9c18ea0525d))
- Refine url - ([58fdc69](https://github.com/koharu-rs/koharu/commit/58fdc6904e117496177a855087ea7aae52b215e1))
- Pypi mirror - ([4cb21fd](https://github.com/koharu-rs/koharu/commit/4cb21fd4bea54d16566c407da1e3d84e28457aeb))

### ⚙️ Miscellaneous Tasks

- Format code - ([02ce9c8](https://github.com/koharu-rs/koharu/commit/02ce9c861835666c28601aa6b77a44b28c049748))
- Format code - ([fea5b3d](https://github.com/koharu-rs/koharu/commit/fea5b3d9474d728db980f08fae2d7dabbbfff1b1))

### Release

- 0.12.0 - ([369cd64](https://github.com/koharu-rs/koharu/commit/369cd64a4c252b994dd8f6bb8c26c377c1cc79a1))


## [0.11.0](https://github.com/koharu-rs/koharu/compare/0.10.1..0.11.0) - 2025-12-04

### ⛰️  Features

- Use local directory if portal - ([25dddf7](https://github.com/koharu-rs/koharu/commit/25dddf7e3c9ca582d686fc1aec4eb5a0dd41e970))
- Auto detect font family order - ([2fc5af2](https://github.com/koharu-rs/koharu/commit/2fc5af27a6132656d5f767eb09bb38eab8b95569))
- Export and batch export - ([a788ed3](https://github.com/koharu-rs/koharu/commit/a788ed38836b6642d8576737c31aa59d1280bf70))
- Only inpaint mask inside boxes - ([8d1cacf](https://github.com/koharu-rs/koharu/commit/8d1cacf3c678e0aef18a04f2ee0755dfb30b5cae))
- Batch show status - ([a716b65](https://github.com/koharu-rs/koharu/commit/a716b65757b37829a2fb94833a2211ba97e9d067))
- Batch process - ([cc22d75](https://github.com/koharu-rs/koharu/commit/cc22d752aadc92cd6bd43f55113f69c2d9aa21fa))
- Metal fft - ([cf44d26](https://github.com/koharu-rs/koharu/commit/cf44d2684b71a8c072d19e622ce67394950c24f9))
- Use cufft - ([20a3080](https://github.com/koharu-rs/koharu/commit/20a3080e4fed760a03d97e35bfac686c63905f4a))
- Add cudnn support - ([ef89ee8](https://github.com/koharu-rs/koharu/commit/ef89ee8e0375b19cc5039a37a63932c410eb5c05))

### 🐛 Bug Fixes

- Wheels matching on Linux ([#49](https://github.com/koharu-rs/koharu/issues/49)) - ([9dbb400](https://github.com/koharu-rs/koharu/commit/9dbb4009f0b2ccc7ac4f2441e75d16c24a44dbc2))
- Center compensation should always be positive - ([8a65ee7](https://github.com/koharu-rs/koharu/commit/8a65ee78afcd04ec8c4348ed9a4c83a6621f3201))
- More merge errors - ([0857670](https://github.com/koharu-rs/koharu/commit/08576708c2eff117657ee7b2e2dfb4fe2b5a5423))
- Merge error - ([1e28f7d](https://github.com/koharu-rs/koharu/commit/1e28f7d17136fd12ca1cca76d05ef8129118e494))
- Center compensation bug in vertical layout - ([c47efae](https://github.com/koharu-rs/koharu/commit/c47efae558a6c73df77c51d36d19478cbeb71afc))
- Resize, batch and UI fixes - ([35e4f90](https://github.com/koharu-rs/koharu/commit/35e4f903c5e2a5961432860591f2a548cd1e4c62))
- Only compensate on selected axis - ([8398630](https://github.com/koharu-rs/koharu/commit/83986300c58c71b142fdb9d5239882f914efeb21))
- Horizontal latin min fontsize limit - ([7e5e016](https://github.com/koharu-rs/koharu/commit/7e5e01653dede0c8416f5a4d246ea6b244788538))
- Break on whitespace and centeralize text - ([5306828](https://github.com/koharu-rs/koharu/commit/530682879b6d14cab37d0a5662d6969e367e7f94))
- Latin should not in vertical - ([13bb6d3](https://github.com/koharu-rs/koharu/commit/13bb6d356fe8876fb43ea6d6af98693b083db886))
- Add macOS default fonts and skip non normal variants - ([15177dc](https://github.com/koharu-rs/koharu/commit/15177dc7830b3b377e43f05c7f111597104e3cfe))
- Vertical magic spacing - ([400e822](https://github.com/koharu-rs/koharu/commit/400e822893ea5fe80644d3318c6b086c33124495))
- Adjust vertical layout for small glyphs - ([012c217](https://github.com/koharu-rs/koharu/commit/012c217c1b2a244411441767057d912ccbcf1924))
- Latin character in CJK text vertical hack - ([a30d525](https://github.com/koharu-rs/koharu/commit/a30d525ee36a583bf519fe7d2aa7be5551cb9125))
- Order font by preferred language - ([8ec4d94](https://github.com/koharu-rs/koharu/commit/8ec4d9470758928abb71153e91085288450ac6b0))
- Font size bisearch fix - ([4d6d0ce](https://github.com/koharu-rs/koharu/commit/4d6d0cefd1b3297a6cd0a32e92b234f8fd65eba8))
- UI fixes - ([d6b13a7](https://github.com/koharu-rs/koharu/commit/d6b13a74d0d82db208b121c50c032d2b18e8a0b8))
- Fallback to Yahei - ([f1ab8a2](https://github.com/koharu-rs/koharu/commit/f1ab8a2506d8183f5a41469b197e888b3b22f3dc))
- Order llm by locale - ([005829c](https://github.com/koharu-rs/koharu/commit/005829c84091f19751729db12614108db5583476))
- Use gpu to postprocess - ([5f870ec](https://github.com/koharu-rs/koharu/commit/5f870ecf7eb544cef5fe572c4dc82405235952dc))
- Fft precision - ([236f923](https://github.com/koharu-rs/koharu/commit/236f9231e9e22f646de762439a5702632e5afabe))
- Mask - ([2b423b9](https://github.com/koharu-rs/koharu/commit/2b423b97cf90ae17fbc3b647e0e5bfda99bc6594))
- Metal - ([d47b91c](https://github.com/koharu-rs/koharu/commit/d47b91cef3df1a92e76808467d0df87f9997bdae))
- Macos - ([45ca74b](https://github.com/koharu-rs/koharu/commit/45ca74bf4c72c2ae52966b330cb2f8f57dc393e7))
- Lama - ([0b49d62](https://github.com/koharu-rs/koharu/commit/0b49d622a528092322bd4bcf19d6f65cc0a5495e))
- Preprocess and postprocess - ([7f10dea](https://github.com/koharu-rs/koharu/commit/7f10dea8ad1ab6a55d461b145c1cbabae0aa1805))

### 🚜 Refactor

- Use koharu-ml - ([072273f](https://github.com/koharu-rs/koharu/commit/072273f89fa923543cf22e40a025661965237272))
- Rename models to ml - ([220750b](https://github.com/koharu-rs/koharu/commit/220750b3e472fcbe8cc9270d836cea0d69daf759))
- Replace onnx with candle - ([55ffc94](https://github.com/koharu-rs/koharu/commit/55ffc94323ecef33db8a8c66a5b99b2a84aae9a3))
- Replace onnx with candle - ([a594bfc](https://github.com/koharu-rs/koharu/commit/a594bfc09a6a8c23764a3c99bbb821f5c0832dae))
- Correct ctd behavor - ([324cd22](https://github.com/koharu-rs/koharu/commit/324cd22adb598c2869cc1db2ff9bf1ae522f1cd6))
- Replace onnx with candle - ([8a07783](https://github.com/koharu-rs/koharu/commit/8a07783dc4b210fd6a73ca8ed86826a0318ea46a))
- Dbnet & unet - ([8ceafdb](https://github.com/koharu-rs/koharu/commit/8ceafdb0e302e34631a4320398038f54c6811af0))
- Yolov5 - ([ba49323](https://github.com/koharu-rs/koharu/commit/ba493239b0b59534f265a2d2e36423c728c1e470))
- Use pure FFT for lama - ([7803ba8](https://github.com/koharu-rs/koharu/commit/7803ba8a2d8e6c662d2926691f3d7833883f2c3d))

### 📚 Documentation

- Add horizontal rule in README for better section separation - ([55fab1d](https://github.com/koharu-rs/koharu/commit/55fab1dd4ee0bdeeda831e17e558161ff68876e1))
- Update license section in README files - ([e2cdf7a](https://github.com/koharu-rs/koharu/commit/e2cdf7a185de8dcdff996cb0f85cf062af1f3c9c))

### ⚡ Performance

- Add instruments - ([017f2a7](https://github.com/koharu-rs/koharu/commit/017f2a75a7747731ab495a8b5da9e6b99eab7cce))
- Use GPU to resize - ([bb98ff4](https://github.com/koharu-rs/koharu/commit/bb98ff42f735bb551cbf6b72bf043ab5c4706821))
- Use GPU to resize and postprocess - ([8a9a1f3](https://github.com/koharu-rs/koharu/commit/8a9a1f3044a15f846f4ac5bd4fbbe93e340012cd))
- Avoid cpu offload - ([da1097d](https://github.com/koharu-rs/koharu/commit/da1097d537af64ef7317e12b34c67b1760a1466a))

### ⚙️ Miscellaneous Tasks

- Update deps - ([a65f8fe](https://github.com/koharu-rs/koharu/commit/a65f8feb795d3d98f12d3201f42823dcfbcffadb))
- Move sys-locale to workspace deps - ([d5ab31c](https://github.com/koharu-rs/koharu/commit/d5ab31c464d99b41641f7f77d42709e38d86ab77))
- Code style - ([93c86f1](https://github.com/koharu-rs/koharu/commit/93c86f112b5fda4c0d100e44941c24c47b5dfb9b))
- Remove unused deps - ([0a4e185](https://github.com/koharu-rs/koharu/commit/0a4e185d8a2e523def1e02ad5ec6e86d54b10621))

### Release

- 0.11.0 - ([ab47678](https://github.com/koharu-rs/koharu/commit/ab476788fd0a707df68748628e602fb52688af26))


## [0.10.1](https://github.com/koharu-rs/koharu/compare/0.10.0..0.10.1) - 2025-11-25

### 🐛 Bug Fixes

- Use onnxruntime-gpu when cuda enabled - ([c4dcdfb](https://github.com/koharu-rs/koharu/commit/c4dcdfba64a585d5724eb2efbbb4edf0aed16d22))

### Release

- 0.10.1 - ([a33903e](https://github.com/koharu-rs/koharu/commit/a33903e80648f5e8b952f0d3e0a50a0bdd42c01c))


## [0.10.0](https://github.com/koharu-rs/koharu/compare/0.9.13..0.10.0) - 2025-11-25

### ⛰️  Features

- Dynamic loading cuda & onnxruntime - ([02e419e](https://github.com/koharu-rs/koharu/commit/02e419ef1a2f333c119564010355754aad85cc36))

### 📚 Documentation

- Support metal - ([54cf8dc](https://github.com/koharu-rs/koharu/commit/54cf8dc33f154842685839a93f4ecbb9fde148c4))

### ⚙️ Miscellaneous Tasks

- Move update to init phase - ([2cbff02](https://github.com/koharu-rs/koharu/commit/2cbff02162a77c33ca7d43ba10803e36dd181f70))
- Remove profile - ([526d6c8](https://github.com/koharu-rs/koharu/commit/526d6c8620e179b934af24238b68f04f4c578cd8))

### Release

- 0.10.0 - ([d6c3814](https://github.com/koharu-rs/koharu/commit/d6c3814df48cc8fb9354beb396b90c01f592d8c5))


## [0.9.13](https://github.com/koharu-rs/koharu/compare/0.9.12..0.9.13) - 2025-11-24

### 🐛 Bug Fixes

- Release - ([e7e6d3f](https://github.com/koharu-rs/koharu/commit/e7e6d3fe93dc36905204ea06e4ce886cf10f22de))

### Release

- 0.9.13 - ([1855fd7](https://github.com/koharu-rs/koharu/commit/1855fd70d53bc38b6176212058a9d2f21c7c4abe))


## [0.9.12](https://github.com/koharu-rs/koharu/compare/0.9.11..0.9.12) - 2025-11-24

### 🐛 Bug Fixes

- Ci - ([959b0bd](https://github.com/koharu-rs/koharu/commit/959b0bd195d64c172005848aa3045c4e22ac9cba))

### Release

- 0.9.12 - ([e43af4c](https://github.com/koharu-rs/koharu/commit/e43af4c895d7bb16a8fbf5b1e98c5ee846770b91))


## [0.9.11](https://github.com/koharu-rs/koharu/compare/0.9.10..0.9.11) - 2025-11-24

### ⛰️  Features

- Support coreml - ([8816e0c](https://github.com/koharu-rs/koharu/commit/8816e0cbe5d09f091b2be5e7bb3750091570f1ca))
- Support metal - ([d4d67a2](https://github.com/koharu-rs/koharu/commit/d4d67a2f06e78496e453b15c2df8a8e346d3bad2))

### 🐛 Bug Fixes

- Release - ([65787ba](https://github.com/koharu-rs/koharu/commit/65787baedb3f167c0abe982e908ee4f76866d91f))
- Remove suffix - ([ee4a5ba](https://github.com/koharu-rs/koharu/commit/ee4a5badb8e8aa3ca57bd14fb79d67b61d4e0173))
- Support macos - ([d7af7ac](https://github.com/koharu-rs/koharu/commit/d7af7ac4dcc7cdbe44a602757dedc40852172552))
- Update macOS platform tag to universal2 - ([148bfa1](https://github.com/koharu-rs/koharu/commit/148bfa1b0e0a77844e94979e35f6bba26939a0eb))
- Support macos - ([dd91bb7](https://github.com/koharu-rs/koharu/commit/dd91bb76eb00caf76d373d877a0d3c7958721954))

### 📚 Documentation

- Fix link - ([4f70012](https://github.com/koharu-rs/koharu/commit/4f70012b704c435e90a82985d35c082e6ca28ca0))
- Sponsorship - ([e9d56ce](https://github.com/koharu-rs/koharu/commit/e9d56ce66b99c280da00450eac9839e95b9a4c1f))

### ⚙️ Miscellaneous Tasks

- *(ci)* Setup macos - ([5363dc3](https://github.com/koharu-rs/koharu/commit/5363dc3a414060aa126ca808cd2163a3c2967414))

### Release

- 0.9.11 - ([e1c0f09](https://github.com/koharu-rs/koharu/commit/e1c0f094ad1fcb069da45b5154f3f6637d75bd5f))


## [0.9.10](https://github.com/koharu-rs/koharu/compare/0.9.9..0.9.10) - 2025-11-23

### Release

- 0.9.10 - ([4345900](https://github.com/koharu-rs/koharu/commit/43459002f3c14f6aa4917b75cf7b2ff1579ec4ab))


## [0.9.9](https://github.com/koharu-rs/koharu/compare/0.9.8..0.9.9) - 2025-11-23

### ⛰️  Features

- Auto-update - ([38ab31a](https://github.com/koharu-rs/koharu/commit/38ab31a4d83ddcbdb246709797a055039429337f))

### Release

- 0.9.9 - ([89798c2](https://github.com/koharu-rs/koharu/commit/89798c228976cde5456ba22bb5082379e09efd25))
- 0.9.9-alpha.2 (auto-update test) - ([b29d2e8](https://github.com/koharu-rs/koharu/commit/b29d2e868750b45e34c5f5615341f0d11d82d127))
- 0.9.9-alpha.1 - ([d4275c9](https://github.com/koharu-rs/koharu/commit/d4275c9121a6bc7a1d75432e0ca8617cade70512))


## [0.9.8](https://github.com/koharu-rs/koharu/compare/0.9.7..0.9.8) - 2025-11-23

### Release

- 0.9.8 - ([bf42787](https://github.com/koharu-rs/koharu/commit/bf42787aae76f0db4a0c8a7a10711a91bb9186d2))
- 0.9.8-alpha.1 - ([42870fd](https://github.com/koharu-rs/koharu/commit/42870fd2aec837ae064796a68ce1363067c995d7))


## [0.9.7](https://github.com/koharu-rs/koharu/compare/0.9.6..0.9.7) - 2025-11-23

### Release

- 0.9.7 - ([2fe9a62](https://github.com/koharu-rs/koharu/commit/2fe9a620752569ed5a26ed41d3dcf296d08326b7))


## [0.9.6](https://github.com/koharu-rs/koharu/compare/0.9.5..0.9.6) - 2025-11-22

### Release

- 0.9.6 - ([00f048c](https://github.com/koharu-rs/koharu/commit/00f048c8d6155b738037a29c6ef1ee27cfd57e5a))


## [0.9.5](https://github.com/koharu-rs/koharu/compare/0.9.4..0.9.5) - 2025-11-22

### Release

- 0.9.5 - ([1dc8515](https://github.com/koharu-rs/koharu/commit/1dc85157de618f10c68d704c0fd7d2d34a65cb52))


## [0.9.4](https://github.com/koharu-rs/koharu/compare/0.9.3..0.9.4) - 2025-11-22

### 🐛 Bug Fixes

- Bundle cuda at build time - ([dcee290](https://github.com/koharu-rs/koharu/commit/dcee290fe5f8ecdf8a6a02383d77f42195569d4b))

### Release

- 0.9.4 - ([42c1951](https://github.com/koharu-rs/koharu/commit/42c1951058167a341b4f09337a7c6bbe030d8a1b))


## [0.9.3](https://github.com/koharu-rs/koharu/compare/0.9.2..0.9.3) - 2025-11-22

### ⛰️  Features

- Support English text rendering - ([dd25eb5](https://github.com/koharu-rs/koharu/commit/dd25eb55918ae1a87aa16fd161db01046faf13ed))

### 📚 Documentation

- Add screenshots - ([0c9fc3c](https://github.com/koharu-rs/koharu/commit/0c9fc3cd878bb1570018f998337527976a81d153))
- Update README for clarity and consistency in feature descriptions - ([6c8dec2](https://github.com/koharu-rs/koharu/commit/6c8dec2134dc55f9598f2a58f2eebda08c09f79b))

### ⚙️ Miscellaneous Tasks

- UX improvements - ([0e19d01](https://github.com/koharu-rs/koharu/commit/0e19d01e133e4cf51bd5c8c98039f950f5b8df12))

### Release

- 0.9.3 - ([565dd8a](https://github.com/koharu-rs/koharu/commit/565dd8a277262e73077765009a63fb2a4c83e35e))


## [0.9.2](https://github.com/koharu-rs/koharu/compare/0.9.1..0.9.2) - 2025-11-22

### 🐛 Bug Fixes

- Add --no-verify flag to cargo publish command in workflow - ([28286db](https://github.com/koharu-rs/koharu/commit/28286db594c7efd088d070216d83aa0b1ad32832))

### Release

- 0.9.2 - ([93dd4ee](https://github.com/koharu-rs/koharu/commit/93dd4eeda1d3befecb519af48e12b4fce0764ec6))


## [0.9.1](https://github.com/koharu-rs/koharu/compare/0.9.0..0.9.1) - 2025-11-22

### ⛰️  Features

- Auto-prompt - ([af2fd81](https://github.com/koharu-rs/koharu/commit/af2fd81f29715e5c6bf5b9e93c023fee3fd89a00))
- Support SakuraLLM/Sakura-GalTransl-7B-v3.7 - ([f935bd3](https://github.com/koharu-rs/koharu/commit/f935bd3e042a5b0673cac44de7f0c356f81db7e0))
- Add vntl-llama3-8b-v2 support & remove Gemma3 and Qwen2.5 - ([6a04db0](https://github.com/koharu-rs/koharu/commit/6a04db0767505c882e2a83544d8d7e468434adc1))

### 🐛 Bug Fixes

- Correct enum variant casing for SakuraGalTransl7Bv3_7 - ([edebb2c](https://github.com/koharu-rs/koharu/commit/edebb2ca02ed09bdcc6e316447041705d02f6115))

### 🚜 Refactor

- Remove system prompt handling from LlmControls and store - ([773362a](https://github.com/koharu-rs/koharu/commit/773362aea20d7829b5337ec2c72b3220e0c7900b))

### 📚 Documentation

- Update README - ([27280fc](https://github.com/koharu-rs/koharu/commit/27280fc7e73be8bd2e24d13630bc9115b139dcde))

### ⚙️ Miscellaneous Tasks

- *(ci)* Add publish workflow - ([6b87cab](https://github.com/koharu-rs/koharu/commit/6b87cabbfa1c1a117cc89f19a96e63b23c68c794))
- Add Arial font to default font families in TextStyle - ([7eb7f25](https://github.com/koharu-rs/koharu/commit/7eb7f250717f4650e53a5477d104999d86638845))
- Publish to crates.io - ([b2310ae](https://github.com/koharu-rs/koharu/commit/b2310ae7b25b20f363b476e285631b386b7c79ad))

### Release

- 0.9.1 - ([b9b06d5](https://github.com/koharu-rs/koharu/commit/b9b06d5da49f31fbe54c902523adae6a56cfa1d6))


## [0.9.0](https://github.com/koharu-rs/koharu/compare/0.8.0..0.9.0) - 2025-11-21

### ⛰️  Features

- Auto font size - ([a8f2a08](https://github.com/koharu-rs/koharu/commit/a8f2a08bcbac3b45fbf545121cd5754a779b4f56))
- Initial implement for text redering on ui - ([475dc8f](https://github.com/koharu-rs/koharu/commit/475dc8f9ce32ba0831989f8a200324f6d8b8dad7))
- Text rendering via Rust - ([9593057](https://github.com/koharu-rs/koharu/commit/95930575becb26323b747df2ee6262bccfbe514d))
- Add vertical layout features for text shaping - ([48e7ede](https://github.com/koharu-rs/koharu/commit/48e7edeb137ffbad0cb65c1ca595faf58a4d913e))
- Initial impl for text block renderer - ([ed8b7ac](https://github.com/koharu-rs/koharu/commit/ed8b7ac1978eb9811a948ad599a088b4da03a781))

### 🐛 Bug Fixes

- Typo - ([61a09ec](https://github.com/koharu-rs/koharu/commit/61a09ecdf25f7be63812462daaa2c5502b390639))

### 🚜 Refactor

- Reorganize font module exports and add query method - ([702efa5](https://github.com/koharu-rs/koharu/commit/702efa51586cb4578407e39ba25d1de006db4b5d))
- Reorganize module imports and update dylib function calls - ([8975be9](https://github.com/koharu-rs/koharu/commit/8975be92bb9f9ebef12f0d9a7d3e9b77dae0a09d))
- Rewrite renderer - ([0cba676](https://github.com/koharu-rs/koharu/commit/0cba676dd72577d6bb01fe087233019a5727900f))
- Better stucture - ([cbb619c](https://github.com/koharu-rs/koharu/commit/cbb619ceb4c5369dcb9a45d0d82aa81ac5264e18))
- Remove unnecessary componetns - ([7f3ee84](https://github.com/koharu-rs/koharu/commit/7f3ee8442d3a5bdfd50e4c9b228615621e7df06b))

### 🧪 Testing

- Place text to corner - ([f115da9](https://github.com/koharu-rs/koharu/commit/f115da9b886a4d681bc085836ffdc109eef2a157))
- Add vertical text rendering - ([8cd59d8](https://github.com/koharu-rs/koharu/commit/8cd59d88b274d0828cfacce802f022c3acb7d4ff))
- Add test to ensure vertical feature works - ([ae8bdd9](https://github.com/koharu-rs/koharu/commit/ae8bdd9999bb15537052b26afc2c88e65636b209))

### ⚙️ Miscellaneous Tasks

- *(scripts)* Auto-detect cuda - ([45377d2](https://github.com/koharu-rs/koharu/commit/45377d22064825963ee81f9b443cf149ebdde980))
- Add cargo script to package.json - ([ac39540](https://github.com/koharu-rs/koharu/commit/ac39540ad5bb36d22e0652966f8150ac5ddb2794))
- Make clippy happy - ([1d8768e](https://github.com/koharu-rs/koharu/commit/1d8768e2712b49c41076d942e8a32a5826004274))
- Remove unused dependencies (backon, ndarray, unicode-linebreak, rayon) - ([2f867f0](https://github.com/koharu-rs/koharu/commit/2f867f0aa2d13bbdc598220e05f202d7b581343c))
- Remove unused unicode dependencies from Cargo.toml - ([e78a115](https://github.com/koharu-rs/koharu/commit/e78a1154da56ef29e3d8d381de907f575271fad2))

### Release

- 0.9.0 - ([9fffbb8](https://github.com/koharu-rs/koharu/commit/9fffbb86367c64fe86c2d4eb649b27134751b903))


## [0.8.0](https://github.com/koharu-rs/koharu/compare/0.7.6..0.8.0) - 2025-11-12

### ⛰️  Features

- Update llmSystemPrompt for Japanese→English translation - ([a7192ab](https://github.com/koharu-rs/koharu/commit/a7192aba5830b44775c02d9d6a1be529a3747c95))
- Auto scale - ([bbe3a84](https://github.com/koharu-rs/koharu/commit/bbe3a841b9d2ddb71598bcb08933aebcce6b1f84))
- Add context menu for text block management in Workspace - ([1391da9](https://github.com/koharu-rs/koharu/commit/1391da9a945d71bef8b39ce94d9abc7a50f53cfa))
- Implement draft block functionality for text selection in Workspace - ([9958ce6](https://github.com/koharu-rs/koharu/commit/9958ce63d6fdcf8c0a58fb029b8adf433945b901))
- Enhance TextBlockAnnotations with update functionality and transformer support - ([f584401](https://github.com/koharu-rs/koharu/commit/f584401651078229a675fff4ab1184466d2f3456))
- Add update_text_blocks command to modify text blocks in documents - ([ac1eeb9](https://github.com/koharu-rs/koharu/commit/ac1eeb91289b31f9ca53c547f8c377f64dc5a8a2))
- Add default capability configuration - ([4f2e43d](https://github.com/koharu-rs/koharu/commit/4f2e43d45a4a924a9d40b9bad4eac1333c8163b0))
- Add tracing events for download events - ([806b310](https://github.com/koharu-rs/koharu/commit/806b3108078a2a5d521f1ea137dc32eb47dc102c))
- Implement core application structure and functionality - ([5e129e9](https://github.com/koharu-rs/koharu/commit/5e129e938af7beccd28612806518b76dfad01c08))

### 🐛 Bug Fixes

- Ui issue - ([7d0b081](https://github.com/koharu-rs/koharu/commit/7d0b081065448b1bf3c5fdf0182d7d6d90b307a1))
- Ui layout - ([0631160](https://github.com/koharu-rs/koharu/commit/0631160a5a4659e943503238f09b3714305ecd6c))
- Scroll bar - ([272b620](https://github.com/koharu-rs/koharu/commit/272b620e98501cd9250cba2a9cb9b9a425a08ea5))
- Update PROGRESS_WINDOW_EVENT URL to match naming convention - ([b6c7287](https://github.com/koharu-rs/koharu/commit/b6c7287dea0c30806c4204ea6f2314e25fac8835))

### 🚜 Refactor

- Use DOM-based canvas - ([93a9799](https://github.com/koharu-rs/koharu/commit/93a97998b58c4c9694c2c6169a827b0bcbc090a7))
- Update features section in README for clarity and consistency - ([4ce562c](https://github.com/koharu-rs/koharu/commit/4ce562c5720156d863cb891fc78411123a071340))
- Cleanup ui - ([8f0f1b8](https://github.com/koharu-rs/koharu/commit/8f0f1b8408ff472061ae4eaa4fcdaf39761166c8))
- Implement accordion for text blocks in Panels component - ([686698f](https://github.com/koharu-rs/koharu/commit/686698f9835890d4afd3825b19f71cd09f7c603d))
- Streamline Canvas component structure and remove unused functions - ([70e7c71](https://github.com/koharu-rs/koharu/commit/70e7c717b68cb3b0a262ac24f200878d0319f001))
- Simplify MenuBar component structure - ([8bb04f7](https://github.com/koharu-rs/koharu/commit/8bb04f7ffd0919a9cc2fe376776235576117882e))
- Improve UX - ([f97c9ed](https://github.com/koharu-rs/koharu/commit/f97c9edf5f8d874bdade5e5f19b7397c611022e1))
- Enhance logging configuration in initialize function - ([82bfd38](https://github.com/koharu-rs/koharu/commit/82bfd38e334fdb213053fd498512bf4fdddac70f))
- Use stream for http request - ([f4bddb1](https://github.com/koharu-rs/koharu/commit/f4bddb1564e3f04b40622e8231bff6d775d5fdac))
- Remove error logging in setup and replace with panic - ([0339985](https://github.com/koharu-rs/koharu/commit/0339985d58b3326f33ebdcfdcc5fd91855f67248))
- Use async api - ([295e4ee](https://github.com/koharu-rs/koharu/commit/295e4ee059694fec3bda574a283b37e7b0ec34c1))
- Renmae koharu-app to koharu - ([407f1ea](https://github.com/koharu-rs/koharu/commit/407f1eacc1f5b886701747b25302bc75a6b4c330))
- Reorganize dylib handling and update HTTP client references - ([0bd8409](https://github.com/koharu-rs/koharu/commit/0bd840918c1fc0e881fdece48f016ef33b62d87c))
- Simplify model load and offload commands - ([43a39c5](https://github.com/koharu-rs/koharu/commit/43a39c535d49a78fa0ec91e869cea0915fa4763d))

### ⚡ Performance

- Download with http range - ([b6d9cda](https://github.com/koharu-rs/koharu/commit/b6d9cda1da0ea382531e40f3ba689bcaf4d7caae))

### ⚙️ Miscellaneous Tasks

- Enable segmentation mask and inpainted image display - ([cdabe23](https://github.com/koharu-rs/koharu/commit/cdabe230f6396e109357d62c888d58474b6c6700))
- Rename koharu-app to koharu - ([172e06f](https://github.com/koharu-rs/koharu/commit/172e06faead8401628157cfc89fadc0932ec5bb6))
- Update tool modes in Workspace and store, removing 'navigate' and 'text' options - ([eac5950](https://github.com/koharu-rs/koharu/commit/eac5950365d08e9fa627734f2445bc68b7f51313))
- Replace updateBlock with updateTextBlocks for batch updates in TextBlocksPanel - ([90808a0](https://github.com/koharu-rs/koharu/commit/90808a0b8e3c2253ad02bb9cea377741533abbca))
- Add configuration store for detection and inpainting parameters - ([b40d3ba](https://github.com/koharu-rs/koharu/commit/b40d3ba17fc7b576719652c8fcaedf0aa8117649))
- Remove koharu_preview script - ([804958c](https://github.com/koharu-rs/koharu/commit/804958c84e47d12935733941f42811ff5e22cf38))
- Move signing to .github - ([3a62c72](https://github.com/koharu-rs/koharu/commit/3a62c726d38a1b4973f511cf58ed1dd23370ad1a))
- Clippy style - ([d2968f0](https://github.com/koharu-rs/koharu/commit/d2968f02fb6b0c36a706ba32abd62d1d3994a2e7))
- Make clippy happy - ([68bc706](https://github.com/koharu-rs/koharu/commit/68bc706bb4a7447ac78ad55744c0890072632d5f))

### Release

- 0.8.0 - ([7493466](https://github.com/koharu-rs/koharu/commit/7493466fa51387309c6b8b0f1c409fa9533cd592))


## [0.7.6](https://github.com/koharu-rs/koharu/compare/0.7.5..0.7.6) - 2025-11-07

### ⛰️  Features

- Retry on failures - ([430d1a3](https://github.com/koharu-rs/koharu/commit/430d1a3f108dcb769e2562da2f4aa74c329ea8c6))

### Release

- 0.7.6 - ([1e2e14c](https://github.com/koharu-rs/koharu/commit/1e2e14c68248b36bd0878de7de8477f0b4b23b60))


## [0.7.5](https://github.com/koharu-rs/koharu/compare/0.7.4..0.7.5) - 2025-11-07

### 🐛 Bug Fixes

- Download while not preload - ([e4b0c87](https://github.com/koharu-rs/koharu/commit/e4b0c8780929e2fa359484d3b1f3d6f51bd7a249))

### Release

- 0.7.5 - ([eeb4f59](https://github.com/koharu-rs/koharu/commit/eeb4f596be60af23c2df795466645e64b59012f9))


## [0.7.4](https://github.com/koharu-rs/koharu/compare/0.7.3..0.7.4) - 2025-11-07

### 🐛 Bug Fixes

- Onnxruntime dynamic loading - ([7052100](https://github.com/koharu-rs/koharu/commit/7052100856e73210e5ae05e5fd4c5dd71ba2ce27))
- Improve ONNX Runtime dynamic library loading conditions - ([7157186](https://github.com/koharu-rs/koharu/commit/7157186d2eeb3bca275e44b6b24ede4aec5ae4fc))
- Hard-coded dylib loading order - ([ea853e9](https://github.com/koharu-rs/koharu/commit/ea853e9b8c7341f0659abd4bc0fab806e2cb28c6))

### 🚜 Refactor

- Load dylib in data local dir - ([3bcebc8](https://github.com/koharu-rs/koharu/commit/3bcebc8de86f63a68ca83c05e083befb458dca63))

### ⚙️ Miscellaneous Tasks

- We don't need dll at bundle time - ([e3e2a16](https://github.com/koharu-rs/koharu/commit/e3e2a16a43565d7368968c82626c5e8bb290d882))

### Release

- 0.7.4 - ([746669e](https://github.com/koharu-rs/koharu/commit/746669eede6486bdd1e73ef854e9d0745f6a0709))


## [0.7.3](https://github.com/koharu-rs/koharu/compare/0.7.2..0.7.3) - 2025-11-06

### ⛰️  Features

- Refactor CUDA package handling and improve dylib loading in app initialization - ([d442e3c](https://github.com/koharu-rs/koharu/commit/d442e3cd867e32482c1786254be2c14b062bfe26))
- Update dependencies and improve CUDA integration in app initialization - ([32113f3](https://github.com/koharu-rs/koharu/commit/32113f3a6e41c1fe350a7470e5d0ab40d61d830f))
- Add tempfile dependency and implement tests for ensure_dylibs function - ([b0591aa](https://github.com/koharu-rs/koharu/commit/b0591aa9671cd499fa21e39d831ca1f11bd72190))
- Skip if hash matches - ([8717f47](https://github.com/koharu-rs/koharu/commit/8717f47608ba177dac8946a57c6ee4bb806b989b))
- Add zip via http - ([2dd0971](https://github.com/koharu-rs/koharu/commit/2dd0971fb46b0674038422359f83632158e9ada6))

### 🐛 Bug Fixes

- Download cuda libs to current dir - ([17b1e4d](https://github.com/koharu-rs/koharu/commit/17b1e4db9b346a01b001bd01f3e542017a6515a6))

### 🚜 Refactor

- Remove unused dependencies from Cargo.lock - ([a6a6494](https://github.com/koharu-rs/koharu/commit/a6a649464bb2356c6e5a0c61b9ccf635edc9202c))
- Speedup cuda-rt - ([26fdcc6](https://github.com/koharu-rs/koharu/commit/26fdcc6855e1d5dc9246dbce3ef18286829310f2))
- Replace ureq with reqwest in zip.rs and update dependencies in Cargo.toml and Cargo.lock - ([d6853c3](https://github.com/koharu-rs/koharu/commit/d6853c381a800fbcfcbf8863d17d806ea85a0298))
- Replace ureq with reqwest for HTTP requests in fetch_and_extract - ([6c94ee1](https://github.com/koharu-rs/koharu/commit/6c94ee1ec71aadf6ec57472958cbf05413e0d090))
- Switch reqwest client to blocking for synchronous operations - ([86683f0](https://github.com/koharu-rs/koharu/commit/86683f0211a69585c504af8a3d429ec15299bf6e))
- Mark RecordEntry struct as unused - ([23bbf0f](https://github.com/koharu-rs/koharu/commit/23bbf0fce3a827252c7bc8d35b0e9db7ec2caede))
- Make it a runtime lib - ([234c0e9](https://github.com/koharu-rs/koharu/commit/234c0e97a2c20a383ef2a893b93032cc4a0a96ac))
- Simplify workspace members list in Cargo.toml - ([aa643aa](https://github.com/koharu-rs/koharu/commit/aa643aa0054f2209ef33e5d1b864ed1830b338d5))
- Remove CUDA setup function from build script - ([6a9197f](https://github.com/koharu-rs/koharu/commit/6a9197f4236eda4ebbfdce367b093d23421e0169))
- Add cuda-rt crate - ([1613497](https://github.com/koharu-rs/koharu/commit/1613497f9bec78539d90327cd0041b0747958e5c))

### 📚 Documentation

- Remove optional Python dependency from installation instructions - ([81c8a99](https://github.com/koharu-rs/koharu/commit/81c8a99dda16175afbc86aafc3e264584a40dfb9))

### ⚙️ Miscellaneous Tasks

- Set default workspace member to koharu - ([0e668f8](https://github.com/koharu-rs/koharu/commit/0e668f865730e1003fa7d9034116ed0cb9c428d6))
- Enable cuda on windows by default - ([7840aa0](https://github.com/koharu-rs/koharu/commit/7840aa0f25a922bea426892332e997ba5eaf98d9))

### Release

- 0.7.3 - ([db7986a](https://github.com/koharu-rs/koharu/commit/db7986a665bd681be37a518ef8d30d2420345fd1))


## [0.7.2](https://github.com/koharu-rs/koharu/compare/0.7.1..0.7.2) - 2025-11-05

### Release

- 0.7.2 - ([4db1618](https://github.com/koharu-rs/koharu/commit/4db16186984f4bbda99e9caa24d586cc808072dc))


## [0.7.1](https://github.com/koharu-rs/koharu/compare/0.7.0..0.7.1) - 2025-11-05

### 🐛 Bug Fixes

- Update resource paths in tauri.windows.conf.json to specify release directory - ([ae49aa6](https://github.com/koharu-rs/koharu/commit/ae49aa6d2e465c13a1e196de8e7bf893538b96e3))
- Update artifact upload path to include all executable files - ([0aac81d](https://github.com/koharu-rs/koharu/commit/0aac81d1f9baa437bcc5899d1b970c3b6062b6fe))
- Add CUDA_COMPUTE_CAP environment variable to build workflow - ([59b1030](https://github.com/koharu-rs/koharu/commit/59b10307f873493bfd56f3413682c70bc04fe02b))

### 🚜 Refactor

- Switch to tauri nsis - ([67d1a06](https://github.com/koharu-rs/koharu/commit/67d1a0630b1d958faaa967e916d431af9840dfea))

### ⚙️ Miscellaneous Tasks

- Remove unused crate - ([be72ff6](https://github.com/koharu-rs/koharu/commit/be72ff6774718ec6a141b5b174b32b8166206158))
- Enable bundle - ([6706de8](https://github.com/koharu-rs/koharu/commit/6706de871fab31a88ce367dfb978f96de38f6db9))
- Enable bundle - ([31c4e18](https://github.com/koharu-rs/koharu/commit/31c4e18b2b264fb4d65b877d7106a8e3731a1b9f))
- Add updater - ([f12a6a4](https://github.com/koharu-rs/koharu/commit/f12a6a4de089115f0ecd0a09aede626799eee652))
- Add code signing - ([8da4ede](https://github.com/koharu-rs/koharu/commit/8da4edef4b9cbc65567d5da76e6f8cb863453a2c))

### Release

- 0.7.1 - ([5d184ce](https://github.com/koharu-rs/koharu/commit/5d184ce0623251f95d36f3cbf1b91c2cb9e613a3))


## [0.7.0](https://github.com/koharu-rs/koharu/compare/0.6.1..0.7.0) - 2025-11-05

### ⛰️  Features

- LLM translation - ([a1b0ad2](https://github.com/koharu-rs/koharu/commit/a1b0ad2877e9c01eebcdf1c2ef3940220cd09afd))
- Add llm commands - ([aac6474](https://github.com/koharu-rs/koharu/commit/aac6474b6f7b9564b966c56fa52789e3925819c0))
- Implement llm in koharu - ([9240ca1](https://github.com/koharu-rs/koharu/commit/9240ca1a1bcb7bdb57b14e66e09c1d97f1e9de1c))
- Prompt format - ([3a2d078](https://github.com/koharu-rs/koharu/commit/3a2d078268c427d13b5672b26147e500c969f462))
- Add Sakura1_5BQwen2_5_1_0 - ([326fc34](https://github.com/koharu-rs/koharu/commit/326fc34e8584aa74b2c68e4f2c7681db16da0c17))
- Add Qwen2_5_1_5BInstruct - ([5fbd1ba](https://github.com/koharu-rs/koharu/commit/5fbd1bac8c02f980d93d8445d80d58161999c992))
- Llm crate - ([bcf118d](https://github.com/koharu-rs/koharu/commit/bcf118d8d8e55c7f455cbd78be6b6fc9e59397e8))
- Add dilate and erode param - ([f21ec06](https://github.com/koharu-rs/koharu/commit/f21ec062cb91cfd7d7886503ebc1cf5f008695b3))

### 🐛 Bug Fixes

- Disable default features of tokenizers to avoid build issue - ([b2fe080](https://github.com/koharu-rs/koharu/commit/b2fe0803b49df6db7dd357861d000d2c87e279ba))
- Add missing step for MSVC development command setup - ([d08925f](https://github.com/koharu-rs/koharu/commit/d08925f17c2a7e56e5352c0bf63d2c586b4e5f69))
- Update CUDA_COMPUTE_CAP to 121 - ([d1cf241](https://github.com/koharu-rs/koharu/commit/d1cf241c7d0ca09098aeb518abe0dcbede96192d))
- Remove futures - ([93e007e](https://github.com/koharu-rs/koharu/commit/93e007e65eb19ec972b6ca177848e0d9344a614c))
- Correct model identifiers for Qwen2 and update README links - ([f7405d2](https://github.com/koharu-rs/koharu/commit/f7405d2753fd5178b2d646aa2a571f462941baf0))
- Use lowercase and remove prompt from output - ([29dd2c0](https://github.com/koharu-rs/koharu/commit/29dd2c02bed147feddf1573637ba8bbcbc177a4b))
- Centralize SplashScreen - ([f7b7171](https://github.com/koharu-rs/koharu/commit/f7b71718e3027027728433f496d764fa068785fd))

### 🚜 Refactor

- Production-ready - ([6438cc4](https://github.com/koharu-rs/koharu/commit/6438cc4cc9dd5024891ea8de93af568d79414f12))
- Make the llm ready to use - ([c9bb0c7](https://github.com/koharu-rs/koharu/commit/c9bb0c711f64cb651844cb864212f4c94d6ae6cf))

### 📚 Documentation

- Add logo to README for improved visual appeal - ([b8cfe32](https://github.com/koharu-rs/koharu/commit/b8cfe32f2e3a7bb50a45b675cd8b658c694cbc6f))
- Enhance README with detailed features and model descriptions - ([4abc8e8](https://github.com/koharu-rs/koharu/commit/4abc8e83192c2c676ef8aef4124830375d7a0cbc))
- Update README for improved clarity and structure - ([6404944](https://github.com/koharu-rs/koharu/commit/6404944ace0c3c26f3697bd1bb7f9a0c6d35ffd9))
- Update README to include CUDA installation instructions for candle - ([3672c2e](https://github.com/koharu-rs/koharu/commit/3672c2eac2c7c7c6fbaf8d4f2e3a4cc12ca8da2c))

### ⚙️ Miscellaneous Tasks

- Add cuda setup to release workflow - ([32e2a09](https://github.com/koharu-rs/koharu/commit/32e2a095064d64ea858350c595cac3f3ac23060e))
- Build cuda features - ([f1e962c](https://github.com/koharu-rs/koharu/commit/f1e962c79ee94ad984a806b1e656a03243263a68))
- Remove unused futures dependency from Cargo.toml - ([6a7a285](https://github.com/koharu-rs/koharu/commit/6a7a2852436c825b57549caced6998a1d015a988))
- Update package version to 0.7.0 and add related projects section in README - ([9f05afa](https://github.com/koharu-rs/koharu/commit/9f05afa75a85f367ca83e1e549080345e5c487bf))

### Wip

- Llm crate - ([40f79c7](https://github.com/koharu-rs/koharu/commit/40f79c7a7b05e035559926e17585f6081f681634))


## [0.6.1](https://github.com/koharu-rs/koharu/compare/0.6.0..0.6.1) - 2025-11-03

### Release

- 0.6.1 - ([d64cd79](https://github.com/koharu-rs/koharu/commit/d64cd79e92578027a2eee2b13ffeae1ac67cf3b2))


## [0.6.0](https://github.com/koharu-rs/koharu/compare/0.5.0..0.6.0) - 2025-11-03

### 🐛 Bug Fixes

- Canvas scollbar - ([a39f552](https://github.com/koharu-rs/koharu/commit/a39f5524eb610ff4219b3ff0025754a648a012c8))
- Add page number to thumbnails - ([91ba251](https://github.com/koharu-rs/koharu/commit/91ba25197da814b809dc126efb0ef79fa43476e8))
- Thumbnails panel - ([988c057](https://github.com/koharu-rs/koharu/commit/988c057478a88869b726ca147209d21c7bb57aad))

### 🚜 Refactor

- Make Rust the source of truth - ([dc2f168](https://github.com/koharu-rs/koharu/commit/dc2f168263674e4c7fdcb8224fe43f504ca0802e))
- Simplify image.rs - ([4f18e80](https://github.com/koharu-rs/koharu/commit/4f18e805e55e763438ac29c49c04f426929631c8))
- Replace react context with zustand - ([df068e7](https://github.com/koharu-rs/koharu/commit/df068e76646fe11d29b5a7be37d3b935f2fbdb03))
- Remove update - ([b63d6a3](https://github.com/koharu-rs/koharu/commit/b63d6a3aa9556da7142a319a01c64485540cde60))
- Impl state - ([4294399](https://github.com/koharu-rs/koharu/commit/429439902eec755a38c6a7a4291c4716e8c01966))
- Setup Tauri - ([0293296](https://github.com/koharu-rs/koharu/commit/0293296c3ae230aa8e6bbebdc74cf8ee6387ac76))
- Style components - ([0853572](https://github.com/koharu-rs/koharu/commit/08535727f0ff786a592c55de68f0db217213554b))
- Add initial next.js - ([7b15572](https://github.com/koharu-rs/koharu/commit/7b155725b87064f9e0287152329aedb9d19aa56f))
- Remove Slint - ([b747436](https://github.com/koharu-rs/koharu/commit/b74743694a13d15c4452f6bb8f5ffab802512716))

### 📚 Documentation

- Update README to clarify installation instructions and dependencies - ([3e1557d](https://github.com/koharu-rs/koharu/commit/3e1557dcc17da2dda484293046532058195d3352))
- Update GUI framework reference from Slint to Tauri - ([d5f3c58](https://github.com/koharu-rs/koharu/commit/d5f3c5890ee69251e460050a0d535628def94afe))
- Update dev steps - ([8cebcaa](https://github.com/koharu-rs/koharu/commit/8cebcaad4e52d0f18f466b71f9bc1cc12b53651f))

### 🎨 Styling

- Update splash screen text colors to pink - ([b8df66e](https://github.com/koharu-rs/koharu/commit/b8df66e03ba7c64eea23212b57e66a6b399cf13d))

### ⚙️ Miscellaneous Tasks

- Bump version to 0.6.0 - ([1b16609](https://github.com/koharu-rs/koharu/commit/1b1660944d424415e0e3726810f059bcd7b6f2fa))
- Add params to detect - ([27407a5](https://github.com/koharu-rs/koharu/commit/27407a55b4d87819b9b9710e2d5da35e1c7af41c))
- Remove unused lib - ([5f90727](https://github.com/koharu-rs/koharu/commit/5f90727a5f815fe9e0e680ff1f6c05714528e74a))
- Modify GHA to adapt tauri - ([31c298d](https://github.com/koharu-rs/koharu/commit/31c298db320564d13e10d6e96549a0cade5d33af))
- Stop publishing crates - ([074a15d](https://github.com/koharu-rs/koharu/commit/074a15db4e736611a8927ee9c2a57038b4a32b82))

### Build

- *(deps)* Bump clap from 4.5.50 to 4.5.51 ([#15](https://github.com/koharu-rs/koharu/issues/15)) - ([b295f12](https://github.com/koharu-rs/koharu/commit/b295f12bf065f5694795115e9275d5294b3dbd4e))

### Release

- 5.0.1 - ([ca9c856](https://github.com/koharu-rs/koharu/commit/ca9c856467e2b9a6ac2b8a9f01f6524909767674))


## [0.5.0](https://github.com/koharu-rs/koharu/compare/0.4.0..0.5.0) - 2025-10-28

### ⛰️  Features

- Inpaint - ([5de14dc](https://github.com/koharu-rs/koharu/commit/5de14dcc5ab8e53dc0bbf4f2982bbb7cc76f718a))
- Multiresolution blending with tiled inpainting - ([27d59d0](https://github.com/koharu-rs/koharu/commit/27d59d0ce197ea5e865da216d797da0f8646fa66))

### 📚 Documentation

- Reorganize README for clarity and remove outdated sections - ([d0645de](https://github.com/koharu-rs/koharu/commit/d0645dea0adb340034bd3349fddacb0a871a949e))
- Rewrite README.md - ([d38e9e2](https://github.com/koharu-rs/koharu/commit/d38e9e2f4053b98a786a850e2828eb50d539f9a0))
- Update README to clarify model downloading and ONNX conversion - ([1edc631](https://github.com/koharu-rs/koharu/commit/1edc6314909a5f6f85171970a4b1192a36a55c18))
- Enhance dev and cuda part - ([d46969d](https://github.com/koharu-rs/koharu/commit/d46969db161ec826ea326961ae7dd3c03c6ffea5))

### ⚙️ Miscellaneous Tasks

- Add publish workflow - ([0524502](https://github.com/koharu-rs/koharu/commit/0524502d10e2cc4eb007b4533db673d56dc43f4c))
- Remove unused ONNX inference script - ([43c0722](https://github.com/koharu-rs/koharu/commit/43c0722bd51ce344210776061b1c6f8f4f973761))
- Update deps - ([83c9275](https://github.com/koharu-rs/koharu/commit/83c927549f8c8506dd0e759b37df6855b058e843))
- Add app ico - ([56b4a75](https://github.com/koharu-rs/koharu/commit/56b4a756a19d4cf6ee62678c24aedae3be688c77))
- Apply cargo clippy - ([0cb2c97](https://github.com/koharu-rs/koharu/commit/0cb2c9715668ca11865c1dd9058c29bfd5656684))

### Release

- 0.5.0 - ([981079e](https://github.com/koharu-rs/koharu/commit/981079e29d85499f266e40a9f3ffb1dc2007fb0a))


## [0.4.0](https://github.com/koharu-rs/koharu/compare/0.3.1..0.4.0) - 2025-10-28

### ⛰️  Features

- Bundle cuda and cudnn - ([063c4bd](https://github.com/koharu-rs/koharu/commit/063c4bd939d206ba9d7ec175e73542320c5f7ccc))

### 🐛 Bug Fixes

- Ensure Spinner is indeterminate in InProgressOverlay - ([256a3a2](https://github.com/koharu-rs/koharu/commit/256a3a299be6efdc2d0d15d2f0bf346e4ccfdf19))

### ⚙️ Miscellaneous Tasks

- Add cuda flag - ([91e9d69](https://github.com/koharu-rs/koharu/commit/91e9d69c9b90dcc1195816ca1a3354d050629590))
- Bump version to 0.3.1 - ([74363ab](https://github.com/koharu-rs/koharu/commit/74363ab405ab0b9615f965b70ae2b335b4a44e35))
- Rename channel to win - ([cc860c2](https://github.com/koharu-rs/koharu/commit/cc860c2fbd6fd38d7409ab62044cdec6e07219c2))

### Release

- 0.4.0 - ([605525f](https://github.com/koharu-rs/koharu/commit/605525ffa184665e226fabd031ca4f1f6fc8b5d7))


## [0.3.1](https://github.com/koharu-rs/koharu/compare/0.3.0..0.3.1) - 2025-10-27

### 🐛 Bug Fixes

- Fix channel - ([0801903](https://github.com/koharu-rs/koharu/commit/0801903b14f27dd491384fb0bbc333aacef58c50))


## [0.3.0](https://github.com/koharu-rs/koharu/compare/0.2.3..0.3.0) - 2025-10-27

### 🐛 Bug Fixes

- Fix update logic - ([a92cbfd](https://github.com/koharu-rs/koharu/commit/a92cbfd0f114bae45deb6ca3e5694b54de9b58aa))
- Fix ci - ([71dacc7](https://github.com/koharu-rs/koharu/commit/71dacc7e3f12f7de6ea18dd21930da42bda282ad))

### 📚 Documentation

- Add dev steps - ([39d9443](https://github.com/koharu-rs/koharu/commit/39d9443f6551c24ab9aa009dd236a600ad394fab))

### Release

- 0.3.0 - ([cf07472](https://github.com/koharu-rs/koharu/commit/cf0747220cc4aae421adff3fb2c6091937e52fd8))


## [0.2.3](https://github.com/koharu-rs/koharu/compare/0.2.2..0.2.3) - 2025-10-27

### Release

- 0.2.3 - ([eedd6ea](https://github.com/koharu-rs/koharu/commit/eedd6eaa8242b629cf4ab41dd0224b69a4883ecc))


## [0.2.2](https://github.com/koharu-rs/koharu/compare/0.2.1..0.2.2) - 2025-10-27

### 📚 Documentation

- Add installation guide - ([62697df](https://github.com/koharu-rs/koharu/commit/62697df6d1a4f772d76bae1444a31704072a8007))

### ⚙️ Miscellaneous Tasks

- Bump version to 0.2.1 - ([d1b693d](https://github.com/koharu-rs/koharu/commit/d1b693d6bcb268785c63fc645d086d770b5cd3f5))

### Release

- 0.2.2 - ([e46a02c](https://github.com/koharu-rs/koharu/commit/e46a02c9fe7d5166d0112978e4ab6730583cc805))


## [0.2.1](https://github.com/koharu-rs/koharu/compare/0.2.0..0.2.1) - 2025-10-25


## [0.2.0](https://github.com/koharu-rs/koharu/compare/0.1.11..0.2.0) - 2025-10-25

### ⛰️  Features

- Ocr - ([05d6976](https://github.com/koharu-rs/koharu/commit/05d6976fab73657926c6eddfb76b4114ab53039b))
- Detection - ([d59d26e](https://github.com/koharu-rs/koharu/commit/d59d26efaef942f859def8bcc1ded24ee57f02c2))

### 🐛 Bug Fixes

- Fix release issue - ([2af5750](https://github.com/koharu-rs/koharu/commit/2af57504dbeaa81346b74210c630b06a7944165a))
- Images with wrong suffix not able to load - ([b71ff6e](https://github.com/koharu-rs/koharu/commit/b71ff6e5e40f8e47bd0a2f52bb06719fc34f5b7a))
- Improve error handling in image opening function - ([c5d9016](https://github.com/koharu-rs/koharu/commit/c5d901643fa9846171abead9838197c6c2e06495))
- Update image handling in detection function and improve error logging - ([0f3e3c7](https://github.com/koharu-rs/koharu/commit/0f3e3c7abbf2dc52f188ee50db03d69bd49cf352))
- Update state management to useEditorStore in App component - ([cf824f4](https://github.com/koharu-rs/koharu/commit/cf824f4d317959c40e70811497886bc6177ffad2))

### 🚜 Refactor

- Streamline operations - ([66b2cd9](https://github.com/koharu-rs/koharu/commit/66b2cd9884822f96895de8c72e084132249e8525))
- Single page editor - ([4826341](https://github.com/koharu-rs/koharu/commit/4826341f3c88051247c0505ddfa7ee9d2401ca05))
- Replace RwLock with Mutex for AppState management and move AppState to its own module - ([7f7a79c](https://github.com/koharu-rs/koharu/commit/7f7a79c3529172bf093e62d5f115d20b70143208))
- Rename Result type to CommandResult for consistency - ([5fee960](https://github.com/koharu-rs/koharu/commit/5fee96060c8216c11fedaeb39ad16ebd1b4f7f54))
- Add commands.rs - ([bcd7f70](https://github.com/koharu-rs/koharu/commit/bcd7f7025469343966916b80ba051093304370d1))
- Remove onnxruntime-web - ([5e23c2d](https://github.com/koharu-rs/koharu/commit/5e23c2d8fab6d37928487f57ec2212bab116c703))

### ⚡ Performance

- Improve image loading time - ([914c36d](https://github.com/koharu-rs/koharu/commit/914c36d47c85aa65eebfdf2c2cefd3f6de228944))

### 🎨 Styling

- Format slint features for better readability - ([f050dc0](https://github.com/koharu-rs/koharu/commit/f050dc018837ba7fb456f7d4a6e08e72921047aa))

### ⚙️ Miscellaneous Tasks

- Use winit with femtovg-wgpu render - ([ad8af8c](https://github.com/koharu-rs/koharu/commit/ad8af8ce0656a28a76149979f4a5be195943545e))
- Update deps - ([a6cc909](https://github.com/koharu-rs/koharu/commit/a6cc909a0bf1da02d5b9c296d8e9d96885cfa981))
- Add rust GHA - ([596488d](https://github.com/koharu-rs/koharu/commit/596488dda70ed59408a632ea50acd70875f957cc))
- Update deps - ([523df69](https://github.com/koharu-rs/koharu/commit/523df696ff6bde2851f4d0096b775777f1ab4e21))
- Separate logic into its own module - ([2e142fb](https://github.com/koharu-rs/koharu/commit/2e142fb66dbba8364ba3d6b3b059004f17301b13))
- Add alias and env to support live preview - ([8528d8a](https://github.com/koharu-rs/koharu/commit/8528d8ab8c5cb660c7a005aac05a0e7669d635e0))
- Publish sub-crates - ([e66999f](https://github.com/koharu-rs/koharu/commit/e66999ff89d64c36b8cd73f3a2508685e2cf47a3))
- Bump version for sub-crates - ([b93de9e](https://github.com/koharu-rs/koharu/commit/b93de9e956bf8b5ff4b678ab3e933ff6604babbb))
- Bump version for 0.2.0 - ([bbd3067](https://github.com/koharu-rs/koharu/commit/bbd30679502026a859080a3c371f72ecffca3afd))
- Update deps - ([8e9c41f](https://github.com/koharu-rs/koharu/commit/8e9c41faa813372f3654488db714774072ddc494))
- Update deps - ([dbc614a](https://github.com/koharu-rs/koharu/commit/dbc614a8b6e5c441c84b178ccdec1b90a464e562))
- Update dependencies in package.json and bun.lock to latest versions - ([fe6c1dd](https://github.com/koharu-rs/koharu/commit/fe6c1ddd7a81cdd126adcae0a766c6d590669e63))
- Remove unused wasm-bindgen dependency from Cargo.toml - ([1c0ada3](https://github.com/koharu-rs/koharu/commit/1c0ada3098dec0567c445855eab0ea699d83ecc3))
- Update @types/node and @types/react to latest versions - ([6605476](https://github.com/koharu-rs/koharu/commit/66054766a89adca0a67c4a63999e4b2534d2d596))
- Update dependencies in package.json and bun.lock - ([a4a9bbe](https://github.com/koharu-rs/koharu/commit/a4a9bbea856229edf6853cba8c56e0550adbfa15))
- Update description and windows capabilities in default.json - ([a560524](https://github.com/koharu-rs/koharu/commit/a56052484465156a25d60cd3e8b92e2bca8b3882))

### Release

- 0.2.0 - ([ba28a1a](https://github.com/koharu-rs/koharu/commit/ba28a1a5d8362c32414d95b8a15ff6b33ef9af40))


## [0.1.11](https://github.com/koharu-rs/koharu/compare/0.1.10..0.1.11) - 2025-08-06

### 🐛 Bug Fixes

- Correct formatting of CUDA paths in README.md - ([7dd4494](https://github.com/koharu-rs/koharu/commit/7dd44946f868eea7b4b983d0d70bf9708c6849f8))

### 🚜 Refactor

- Update section headers in README.md - ([0aeeccb](https://github.com/koharu-rs/koharu/commit/0aeeccba909289c79ff1650c24feb7a62cb7cec0))
- Load cuda - ([6c57cd8](https://github.com/koharu-rs/koharu/commit/6c57cd8041fd8fdff3de41984ea0c6b30097a53a))

### ⚙️ Miscellaneous Tasks

- Update package versions to 0.1.10 - ([66d24ba](https://github.com/koharu-rs/koharu/commit/66d24ba2d66248cfb2ed6d804ebf9999d8796da5))


## [0.1.10](https://github.com/koharu-rs/koharu/compare/0.1.2..0.1.10) - 2025-08-04

### ⛰️  Features

- Add cuda - ([cde9262](https://github.com/koharu-rs/koharu/commit/cde92629069e6724a7277795937ecc84ef90371e))
- Add p-limit library for limiting concurrent inference requests - ([3b825ef](https://github.com/koharu-rs/koharu/commit/3b825ef7ba54b37f11da46171c208db14e136173))

### 🐛 Bug Fixes

- Add tauri cli to root - ([df29d69](https://github.com/koharu-rs/koharu/commit/df29d69552e8fee11b0df8b56b9ad2274e6d7f1d))
- Reduce app size - ([fe85226](https://github.com/koharu-rs/koharu/commit/fe852264ef93e080845faf154ea75deea80b8f51))
- Improve error message formatting in model initialization - ([3736997](https://github.com/koharu-rs/koharu/commit/373699769be6b33f6a2a550a955e65f5b5079d1c))
- Ensure devIndicators is set to false in next.config.ts - ([7d0a2cd](https://github.com/koharu-rs/koharu/commit/7d0a2cda02a3be4a8cc40578c499a9fa30728563))
- Remove loop - ([829a740](https://github.com/koharu-rs/koharu/commit/829a7407d91d1366fb28e0596a587b2a90f5e2e1))
- Debug inpaint - ([6da800d](https://github.com/koharu-rs/koharu/commit/6da800d6ca19ab1afbd71c1fb7dcb1dab68c57ac))
- Use webgpu - ([0ef2b2a](https://github.com/koharu-rs/koharu/commit/0ef2b2ab1923fec3c7eb79ddcca3faf7e347f2cc))
- Initialize lib before using - ([759f7d6](https://github.com/koharu-rs/koharu/commit/759f7d62491aaff26aa3bc999234f8b290a751cb))

### 🚜 Refactor

- Rename selectedTool to tool in Canvas component - ([b3787d2](https://github.com/koharu-rs/koharu/commit/b3787d259f2e5215581856467d3b4e52ed2f8d6a))
- Rename selectedTool to tool in workflow store and related components - ([c3ae4e2](https://github.com/koharu-rs/koharu/commit/c3ae4e235fc97f1a04df0fbf3863b6a4e9b30a19))
- Remove unused settings button and related imports from Topbar component - ([4dd1479](https://github.com/koharu-rs/koharu/commit/4dd1479c90fafcf5ad09d9a9488a9bb34126a252))
- Remove VSCode extensions configuration file - ([e05656a](https://github.com/koharu-rs/koharu/commit/e05656a52c88330c9b93aef37ad440b0987314ae))
- Streamline image resizing and tensor creation in inference function - ([c672115](https://github.com/koharu-rs/koharu/commit/c672115a68dbe7dc0fda8b935a50d2b3c0d1138c))
- Add TODO for improved error handling in model initialization - ([3b97fe4](https://github.com/koharu-rs/koharu/commit/3b97fe45b98715f71858f65d44d42758c7ba3fbe))
- Remove settings page - ([c6273dd](https://github.com/koharu-rs/koharu/commit/c6273dd1e17fcc7eaee1f6d750d641df548fa6f2))
- Use ImageBitmap directly - ([3871b93](https://github.com/koharu-rs/koharu/commit/3871b93b1eb728cc01ec8eb4d9155a38b34d5259))
- Move maskThreshold to inference parameters and relocate non-maximum suppression implementation - ([e1adbd9](https://github.com/koharu-rs/koharu/commit/e1adbd9736e4cf3fd9fcf124bf47e319502f7343))
- Use ImageBitmap - ([e7e1745](https://github.com/koharu-rs/koharu/commit/e7e174577dbcc626a587c7733be42a111bf92fba))
- Use Jimp - ([1b2aebb](https://github.com/koharu-rs/koharu/commit/1b2aebb2e575575bdcc0cd88f04c80b456fc7de1))
- Rename util to utils - ([af35536](https://github.com/koharu-rs/koharu/commit/af3553619d4f365fa8b53fab3499617c5c1ee5c5))
- Remove hooks - ([aaeb76a](https://github.com/koharu-rs/koharu/commit/aaeb76a360fd3da556bb6599cecc315cac08d759))
- Consolidate image and model utility functions into a single directory - ([6269bea](https://github.com/koharu-rs/koharu/commit/6269bea1cc8336093a55137fd17353736eb25f94))
- Remove unused Tauri import and clean up code - ([36afe7f](https://github.com/koharu-rs/koharu/commit/36afe7ff481bb4b0b96f2d50ec5edd310ee2b13d))
- Remove ort and use onnxruntime-web - ([ea893ac](https://github.com/koharu-rs/koharu/commit/ea893ace52aa628e69bcb09c487fb6491ce1fa68))
- Add splash screen - ([1a1464f](https://github.com/koharu-rs/koharu/commit/1a1464f2a58f471925d5ebab03cbb41895828287))

### 📚 Documentation

- Add Rust version requirement to prerequisites - ([39ace09](https://github.com/koharu-rs/koharu/commit/39ace090c23ea55dba33b010c70fa8490b9ca917))
- Remove ONNX model references from README - ([033d3d0](https://github.com/koharu-rs/koharu/commit/033d3d067be04d01aafdc2429f0003c05b99e79d))
- Update README to reflect technology stack and application hosting - ([2a94def](https://github.com/koharu-rs/koharu/commit/2a94def7e404368c5d53fdb18a57bc30ec5553af))
- Update README to remove browser trial reference - ([9a5f7a6](https://github.com/koharu-rs/koharu/commit/9a5f7a68262f746c8b0463bd23380cd3c0c7e72a))

### ⚙️ Miscellaneous Tasks

- Update package version to 0.1.10 - ([b23070f](https://github.com/koharu-rs/koharu/commit/b23070f674cd25e0565147af7d6fa0430c393ee5))
- Rename web to next - ([c33ccd1](https://github.com/koharu-rs/koharu/commit/c33ccd1acf2c31ff9c9c54559cddc6e580055df8))
- Reduce app size - ([62c37fd](https://github.com/koharu-rs/koharu/commit/62c37fda982344a8c3560cbdae1634e98bbb267e))
- Update ort to rc10 - ([4cb3c18](https://github.com/koharu-rs/koharu/commit/4cb3c18491c764eca561e4b423465faebac412fa))
- Update cargo lock - ([c0caae1](https://github.com/koharu-rs/koharu/commit/c0caae197c293ba9b79e03e95d96d65a560d596c))
- Update dependencies in package.json - ([be7ff0b](https://github.com/koharu-rs/koharu/commit/be7ff0bd8da9faad950d2ad77ba9717301d79283))
- Update workspace resolver to version 3 - ([8371194](https://github.com/koharu-rs/koharu/commit/8371194b5ca60446045c71204ba85b16cff76070))
- Update onnxruntime-web to version 1.23.0-dev.20250703-7fc6235861 - ([a7b04c2](https://github.com/koharu-rs/koharu/commit/a7b04c28f87f8b13e649aacd48efc697c9ac6ab2))
- Update Next.js configuration and dependencies - ([0417750](https://github.com/koharu-rs/koharu/commit/0417750751052fe7a93c2362ab3cc4e6f373f287))
- Update prettier to version 3.6.2 in package.json and bun.lock - ([5d98dce](https://github.com/koharu-rs/koharu/commit/5d98dce07ceb7ee089f43ddc426c5d6667c32986))
- Remove .gitattributes file - ([4344ae4](https://github.com/koharu-rs/koharu/commit/4344ae4acccd4cfd15439d3f24a9d0eab3b80f7f))
- Remove web deployment workflow - ([efe2579](https://github.com/koharu-rs/koharu/commit/efe2579e5b2ef2e2d13ec47f36a652ee6c781621))
- Remove experimental directories from .gitignore - ([ab0799f](https://github.com/koharu-rs/koharu/commit/ab0799f61aac0108ba81feb3c242b3dd6a56a95e))
- Update dependencies in package.json files - ([510df2c](https://github.com/koharu-rs/koharu/commit/510df2c765883bfcd55a2e6cb0dd556d12c1453e))
- Update artifact upload condition to only trigger on tag pushes - ([0b1b153](https://github.com/koharu-rs/koharu/commit/0b1b1538b4db11ae04c34aee89afd1fb8c83e669))
- Bump package versions to 0.1.2 - ([63b0fb2](https://github.com/koharu-rs/koharu/commit/63b0fb22c0efb72f920fccc8896962e2a4810bc0))


## [0.1.2](https://github.com/koharu-rs/koharu/compare/0.1.1..0.1.2) - 2025-05-29

### 🐛 Bug Fixes

- Streamline Rust installation step in build workflow - ([45045f3](https://github.com/koharu-rs/koharu/commit/45045f37b4294918ca3780d4af7d222898cb54f0))
- Remove bundling step for Windows 2025 platform - ([31fc42e](https://github.com/koharu-rs/koharu/commit/31fc42e97dc2b26b87ec6a09b9cc820f366d85f8))
- Update condition for Windows Tauri app bundling - ([7cb17f0](https://github.com/koharu-rs/koharu/commit/7cb17f0591f2e7cd4e9cee94d17c0b3b2954cdaf))
- Fix Windows build - ([7b2c0f5](https://github.com/koharu-rs/koharu/commit/7b2c0f5d834eb84e503112f58848650a1e6710b3))
- Place dll into root dir - ([89d1024](https://github.com/koharu-rs/koharu/commit/89d102400eef9f0c45e5ea90098d05acfc702b00))
- Update jq command to use raw output for version retrieval - ([af2d684](https://github.com/koharu-rs/koharu/commit/af2d684d971295d9cf8ce4889c0147eb974c2298))

### ⚙️ Miscellaneous Tasks

- Bump version to 0.1.2 - ([73b06ae](https://github.com/koharu-rs/koharu/commit/73b06aefbf8e1fa9378111e31a6188b2cf34e7d9))
- Refine cuda workflow - ([1763290](https://github.com/koharu-rs/koharu/commit/1763290a4a42a90fbb3952637af29ecaf532398a))
- Fix windows bundle - ([f3fe058](https://github.com/koharu-rs/koharu/commit/f3fe0581ab69836bf2c623c1f88be02af2fe51e7))
- Fix windows - ([968c92a](https://github.com/koharu-rs/koharu/commit/968c92ae993b355dea4b136ca46ff146de25f327))
- Try to fix windows build - ([11f3f67](https://github.com/koharu-rs/koharu/commit/11f3f67229d1faa42bf94ee58699191390677da0))
- Fix windows build - ([4a73ccd](https://github.com/koharu-rs/koharu/commit/4a73ccd9880c8e2412530b7aefe741c1f5284b32))
- Remove unused setting - ([58f8ce6](https://github.com/koharu-rs/koharu/commit/58f8ce6a9974da36cbaae1686b1b28e1e8d69df2))
- Support nsis bundle - ([910e9de](https://github.com/koharu-rs/koharu/commit/910e9dee0515d7caf5b4cb1279b5b5952a362a96))
- Update version retrieval method in build workflow - ([79161c3](https://github.com/koharu-rs/koharu/commit/79161c35985be0de10575d7e42b9f7db1c99ce37))
- Use version from Cargo.toml - ([3c994c2](https://github.com/koharu-rs/koharu/commit/3c994c2914581a9d1fb9e7a9446951d09fbd1c37))
- Use underscore - ([3798941](https://github.com/koharu-rs/koharu/commit/37989411300131444dec7e7f5a44a535e38212b6))
- Fix windows - ([3e3ec59](https://github.com/koharu-rs/koharu/commit/3e3ec59b79b2d529107715803a10d98be2228c05))


## [0.1.1] - 2025-05-28

### ⛰️  Features

- Add progress indicator to splash screen during initialization - ([4af41a0](https://github.com/koharu-rs/koharu/commit/4af41a085ac111fcfc0718f34ba2a4dbeebb9426))
- Store model in indexeddb - ([22c3c51](https://github.com/koharu-rs/koharu/commit/22c3c517defc6645378be12117839558565ed9bc))
- Initial support of web - ([fbcd713](https://github.com/koharu-rs/koharu/commit/fbcd713e9c13d1e9046d2a8ca5b9c7a92ea13262))
- Add system prompt label to TranslationPanel for improved clarity - ([4e29341](https://github.com/koharu-rs/koharu/commit/4e293412f8f9c2c5be758f1820ed395e66227601))
- Update translation logic to use JSON format and improve response handling - ([1e656f0](https://github.com/koharu-rs/koharu/commit/1e656f036aeec88dfbceb7818cc34b32cca6bee6))
- Enhance OCR and Translation panels with badge indicators for text items - ([9d0eb7e](https://github.com/koharu-rs/koharu/commit/9d0eb7ebc8a27f98685bdbdbb014ad5bb32d498f))
- Add confidence and NMS threshold controls in DetectionPanel and update detect function to accept thresholds - ([62b44ba](https://github.com/koharu-rs/koharu/commit/62b44ba68166a8714f0acee9fc83d05bc0767f08))
- Integrate Radix UI themes and update components - ([a7a0eb3](https://github.com/koharu-rs/koharu/commit/a7a0eb3c08a5968a4ea6abc8591fc49bbada1411))
- Split encoder and decoder to reuse encoder outputs for manga-ocr, close #7 - ([f20112e](https://github.com/koharu-rs/koharu/commit/f20112eaf20091635c0aa2af5bbb808c3e48f1fa))
- Use english for UI - ([2fdf7ec](https://github.com/koharu-rs/koharu/commit/2fdf7ec864651b21d4e155a24e1dafcd641df3c0))
- Import react aria - ([fc13d80](https://github.com/koharu-rs/koharu/commit/fc13d80b95a3136a5ce683088af7f0ad43832cc7))
- Add notification - ([14e60e4](https://github.com/koharu-rs/koharu/commit/14e60e4290ce9587f04a82daa680358bc9910a52))
- Parallel inpaint - ([81eed82](https://github.com/koharu-rs/koharu/commit/81eed8261efe91b12eabd022b7fa4da79181d7d3))
- Use correct exported onnx inpaint model - ([15d15db](https://github.com/koharu-rs/koharu/commit/15d15db90fc98b8d13e21c76e4a1b87852cec327))
- Dilate segment mask - ([e47b714](https://github.com/koharu-rs/koharu/commit/e47b7143409a3a41eea17d59f5d524fade697fd2))
- Add logging support and update run function to return a result - ([35ab274](https://github.com/koharu-rs/koharu/commit/35ab2748737628891dce5aa78d17f170c9c080a1))
- Implement image resizing with padding and add revert functionality - ([0204a5d](https://github.com/koharu-rs/koharu/commit/0204a5d6f268e887542d4a4b9034a6e9eb0f6693))
- Free-draggable canvas layout with floating toolbars - ([01cc760](https://github.com/koharu-rs/koharu/commit/01cc760ecd82ff543822cce5f7624ea014e07d7c))
- Scroll mouse wheel to zoom the canvas - ([5c4724e](https://github.com/koharu-rs/koharu/commit/5c4724e757bafcba9026c1dddcd1cabf0cf31743))
- Add lama - ([4ae2fd6](https://github.com/koharu-rs/koharu/commit/4ae2fd6677665ab804b814c306b8a355c5e505a8))
- Add segmentation functionality and update state management - ([6aefd2d](https://github.com/koharu-rs/koharu/commit/6aefd2d0295f59fd753f82bc3fb803892e6c65f4))
- Add CUDA feature support for ort dependency and update build configuration - ([8965151](https://github.com/koharu-rs/koharu/commit/8965151c4faf6eadf561f9d311cdddaf5cdf16e8))
- Trigger OCR automatically when detect complete - ([223753a](https://github.com/koharu-rs/koharu/commit/223753a372d1490a6d5682cd191467b994835fa5))
- OCR text editable - ([5ea3746](https://github.com/koharu-rs/koharu/commit/5ea3746a6ef471b2948a884b1aabd10ff38f7b2f))
- Translate text using stream mode - ([c0aea96](https://github.com/koharu-rs/koharu/commit/c0aea96ff9c2f7ba552149881092edc8ed850fb7))
- Use GPU acceleration when available - ([d649095](https://github.com/koharu-rs/koharu/commit/d64909568ade8e4cdbd08f6559924666b18908c6))
- Highlight selected text item - ([9fd25f0](https://github.com/koharu-rs/koharu/commit/9fd25f0a8cb663274884f2e3e597e1107692ba39))
- Order bboxes - ([727e836](https://github.com/koharu-rs/koharu/commit/727e836dc49c5d233347a519eade047e19e7d521))
- Enhance canvas and detection panel with loading state and reset functionality - ([897f7af](https://github.com/koharu-rs/koharu/commit/897f7afe90c04b0d1e589fd70985a37d4deca478))
- Add blocks state management and render rectangles in canvas - ([c439ef0](https://github.com/koharu-rs/koharu/commit/c439ef07636b5a381eb61ed39743305d1f0e2a48))
- Implement comic text detection and update dependencies - ([0c7d25b](https://github.com/koharu-rs/koharu/commit/0c7d25be60447eb3f0b1e1774dbaedaa66c34b92))
- Add comic text detection functionality and update dependencies - ([9070f43](https://github.com/koharu-rs/koharu/commit/9070f43c3b7b197c8ae05d2415d115a19212607e))
- Add scale control - ([582ead8](https://github.com/koharu-rs/koharu/commit/582ead827920e466c208fed5334104e0cc943b15))
- Add Tauri plugins for store and persisted scope, update dependencies in Cargo and package files - ([120d876](https://github.com/koharu-rs/koharu/commit/120d876a4c5b41d904cc2791388599114bbe599c))
- Enhance canvas layout and improve image handling in Topbar component - ([1d54678](https://github.com/koharu-rs/koharu/commit/1d546780d6f201d2f0971268086efb905750cfd3))
- Add Tauri plugins for dialog and logging, enhance canvas functionality, and improve app structure - ([771255e](https://github.com/koharu-rs/koharu/commit/771255e3365ddaad268a49e79fe0cb4fe01d317b))
- Integrate react-konva for canvas rendering in App component - ([0aca2a1](https://github.com/koharu-rs/koharu/commit/0aca2a1570617768477cbbd562095deff9a3f592))
- Add layout components and tools for layer management - ([d9b5ff1](https://github.com/koharu-rs/koharu/commit/d9b5ff18ff83ae83741ea6553c41a38a4952aa49))
- Enhance image processing with configurable thresholds and bounding box drawing - ([5176216](https://github.com/koharu-rs/koharu/commit/517621624a5452cdd2a20e0957fedfcb69469b15))
- Add image processing and object detection functionality to comic-text-detector - ([96692b5](https://github.com/koharu-rs/koharu/commit/96692b5e6600a5a7ddc0ec5537eba94ee1095135))
- Update dependencies and enhance model session handling in main.rs - ([6a6b246](https://github.com/koharu-rs/koharu/commit/6a6b2464c3e5b1eacb12a6f5f380c6ccc1014b7b))
- Implement main functionality for comic-text-detector and update dependencies - ([7aba290](https://github.com/koharu-rs/koharu/commit/7aba290a2db4a1aa4e722179659b4d31ce455741))
- Add comic-text-detector package with initial implementation - ([155adde](https://github.com/koharu-rs/koharu/commit/155addec952f984b682e7eb169daea1b224d84a9))
- Simplify manga109 to YOLO conversion by removing book selection and updating class mapping - ([2ff157b](https://github.com/koharu-rs/koharu/commit/2ff157b3ba9a4304314864b6ca3f3e518f577e0b))
- Add script to download Blue Archive comics with asynchronous requests - ([98f31a0](https://github.com/koharu-rs/koharu/commit/98f31a0cf4d5c89019b7e98b99eaa716ee326bd6))
- Enhance manga109 to YOLO conversion with 80/20 train/val split and YAML config - ([021eeb3](https://github.com/koharu-rs/koharu/commit/021eeb3e6aa9ef497b03e38da7d3828ebf1ff082))
- Add Puppeteer script for Paperspace login and notebook access - ([adf207e](https://github.com/koharu-rs/koharu/commit/adf207e680a03b7f27973535ad8d7ceb590ad55f))
- Add detection notebook for dataset preparation and training with YOLO - ([af44ec4](https://github.com/koharu-rs/koharu/commit/af44ec49473fa08ae5c234fa4d2f20be287b42e6))
- Add manga109 to YOLO conversion script - ([85b28aa](https://github.com/koharu-rs/koharu/commit/85b28aa926eb0031f6ef3c8be4e7d567528bf69a))
- Initialize Tauri + React application with basic greeting functionality - ([b3ab757](https://github.com/koharu-rs/koharu/commit/b3ab757192fb12f4c4137d1811da12654fec10ac))

### 🐛 Bug Fixes

- Check for navigator before setting wasm.numThreads - ([c9eef09](https://github.com/koharu-rs/koharu/commit/c9eef09e51aacbf41454553439c2fe0e5c114724))
- Inpaint pixel index - ([a0991f2](https://github.com/koharu-rs/koharu/commit/a0991f251d0fcbe31c32c20b13d92e079250381b))
- Correct token ID calculation in OCR inference logic for accurate text extraction - ([92eab6a](https://github.com/koharu-rs/koharu/commit/92eab6a38041844f88bc45b8229d4a53cc614bd2))
- Ensure canvas dimensions default to zero when image data is unavailable - ([a4ed34d](https://github.com/koharu-rs/koharu/commit/a4ed34dd9092eb050c0bff5755c5c710f1fc76c5))
- Adjust position of ScaleControl component for better visibility - ([46d4457](https://github.com/koharu-rs/koharu/commit/46d445790a109e242c80534f658dac44349bd676))
- Add thresholded for mask - ([e379440](https://github.com/koharu-rs/koharu/commit/e37944017c26a7acbbe1b3bcd29824daba7cd5d6))
- Canvas not automatically updated after inpaint operation - ([b333008](https://github.com/koharu-rs/koharu/commit/b3330088a746cf3e146524bd2700d6bad2e8e3e5))
- Update model path in CLI and add BallonsTranslator to .gitignore - ([fe60a2d](https://github.com/koharu-rs/koharu/commit/fe60a2d895d699d02fbb9576c908d75706beb43a))
- Update model path and optimize mask value extraction - ([40801c4](https://github.com/koharu-rs/koharu/commit/40801c4ec79c8b91547e35ae8d7f6700ddd387b1))
- Prevent operations from previous file continuing on new file open - ([d13f2a1](https://github.com/koharu-rs/koharu/commit/d13f2a1272484dca0eec8d643fcf041238069777))
- Use for-await-of to handle asynchronous text processing in inpainting - ([07716e9](https://github.com/koharu-rs/koharu/commit/07716e9b46c2fb4ac108cf0fefee64f5e0999f54))
- Fix the minor error - ([f192ce2](https://github.com/koharu-rs/koharu/commit/f192ce2fe355d627573100b4abbae18daf03d063))
- Update mask interpretation logic for inpainting areas - ([8ca30a9](https://github.com/koharu-rs/koharu/commit/8ca30a945e9892f915741749bfde64ae3a2f20bb))
- Fix mask png and add more examples - ([89ebf36](https://github.com/koharu-rs/koharu/commit/89ebf3669cdd5e0f5c73f680c0a13a6e1459a08d))
- Handle null segmentData in Canvas and clear segment on new image load in Topbar - ([879cd0c](https://github.com/koharu-rs/koharu/commit/879cd0cb6ced6a9eb2ef66d3a310e0a7122ccffa))
- Update README to correct bundle size from less than 10MB to less than 20MB - ([7e3e783](https://github.com/koharu-rs/koharu/commit/7e3e7832ebfaffe7920f9b81e2efe55ca08f9d96))
- Canvas cannot be fully displayed when scrollbar is scrolled to the bottom - ([598c295](https://github.com/koharu-rs/koharu/commit/598c29598ff6ab248422d1d6048b6c50676dcc4d))
- Right panel scrollbar - ([e0d5e3e](https://github.com/koharu-rs/koharu/commit/e0d5e3e0bde84b28ebbedf232b5a5d5856b419af))
- Remove unnecessary blank line in README.md - ([ca0c16e](https://github.com/koharu-rs/koharu/commit/ca0c16ecc4a65d85d711ab52633c48edabe5ed96))
- Redetect when switch tools, settings - ([83ffeba](https://github.com/koharu-rs/koharu/commit/83ffeba9e31c75993bfd2b078a4136a91cc31102))
- Stream translate missing last piece - ([cb82324](https://github.com/koharu-rs/koharu/commit/cb823248dfbd44d7fa9ff623a989f2637a2959e3))
- Specify shell for artifact processing step in release workflow - ([937ece3](https://github.com/koharu-rs/koharu/commit/937ece3913048c6d019c05a311392f8f151d1bb4))
- Refactor artifact upload step to improve handling of paths - ([5a64297](https://github.com/koharu-rs/koharu/commit/5a64297221408f1397c3b4fc04badf554282ea15))
- Update artifact paths formatting for GitHub release upload - ([33c04e3](https://github.com/koharu-rs/koharu/commit/33c04e3c37f9efdd0f7048f293bd5c89f4a5d35c))
- Correct JSON parsing for artifact paths in release workflow - ([7e3d378](https://github.com/koharu-rs/koharu/commit/7e3d378c18c747df6dd43c96262745af28f06b38))
- Add max height and overflow to OCR panel for better layout - ([11e11db](https://github.com/koharu-rs/koharu/commit/11e11db728e1236167c599061b3c332938111065))
- Ocr results got cutted - ([4dacfa5](https://github.com/koharu-rs/koharu/commit/4dacfa5afbb67ed0720c24bbad04454ae8cd7ceb))
- Display detected texts in detection and OCR panels - ([79b902b](https://github.com/koharu-rs/koharu/commit/79b902b8ae59bc8223b73b208c39e45938246f7c))
- Clears blocks only when new image loaded - ([3426a34](https://github.com/koharu-rs/koharu/commit/3426a34567c50e739b81f9a44fda60b74d8cf6e0))
- Fix panic - ([4a0b947](https://github.com/koharu-rs/koharu/commit/4a0b947a27cc0752bbd7fdfdd8513dbfdb5e98d8))
- Simplify ort dependency declaration by removing unnecessary features - ([5d226c3](https://github.com/koharu-rs/koharu/commit/5d226c38f98b555f7e75fab88ea09f55f4cf5d44))
- Ensure stage size is set correctly to match image dimensions - ([10b47af](https://github.com/koharu-rs/koharu/commit/10b47afc997ce8738d54ef95acd1be47f2db348b))
- Ensure file selection is validated before processing in Topbar component - ([1b340a9](https://github.com/koharu-rs/koharu/commit/1b340a91057a0924e662db371953c2d52fc85639))
- Fix typo - ([1f68c49](https://github.com/koharu-rs/koharu/commit/1f68c491d834eae9983088ed82c76592f704e540))
- Fix build step - ([5e7c781](https://github.com/koharu-rs/koharu/commit/5e7c781f2c6a8ee248d8f117e2c48eae5b98260a))
- Fix image loaded - ([c1aee01](https://github.com/koharu-rs/koharu/commit/c1aee01ab43444c0168aae5f4e5619cd707252de))
- Move stageRef.current.destroyChildren() call to ensure proper cleanup before loading new image - ([41d02fb](https://github.com/koharu-rs/koharu/commit/41d02fb46c4002f429a50cbfcfc865ec963fb0a1))
- Add missing description for manga-ocr model in README - ([e9ad2cf](https://github.com/koharu-rs/koharu/commit/e9ad2cf0cc5cd30350fe1c82d3df4970c326eb0f))
- Fix typo - ([8e76902](https://github.com/koharu-rs/koharu/commit/8e7690222407688774d3e687e7f89ff86c7cc272))
- Update gdown command to use placeholder for ID - ([a9180ab](https://github.com/koharu-rs/koharu/commit/a9180ab7ef528926ebd2881922c6e05a0d34826a))
- Correct model import in main.rs - ([f6eab13](https://github.com/koharu-rs/koharu/commit/f6eab139b1da72b4a337dd2d46fdbfa21331387e))

### 🚜 Refactor

- Use sub modules - ([bbdb057](https://github.com/koharu-rs/koharu/commit/bbdb05794a5c5a14f97a48678742d6ce2a5dbffe))
- Implement caching for model downloads to improve performance - ([c8e1c39](https://github.com/koharu-rs/koharu/commit/c8e1c390cbd370c7b15d78a0acb4c26eda3a6748))
- Remove unused packages from Cargo.lock - ([93ea2a6](https://github.com/koharu-rs/koharu/commit/93ea2a6252eb52907e75432fd2e26e15c21e8e9f))
- Remove unused projects and clean up workspace - ([6e0ac91](https://github.com/koharu-rs/koharu/commit/6e0ac913e196d7e6876d435fddcc0059b6e9e83a))
- Remove unused output setting from Next.js configuration - ([4f3d651](https://github.com/koharu-rs/koharu/commit/4f3d6517836e3de16ecd6ad652057e73f99c55a0))
- Simplify Next.js configuration by removing unused image settings and asset prefix - ([fc446ed](https://github.com/koharu-rs/koharu/commit/fc446ed114020e3c7560751d5c4b717479c2dfc9))
- Update ONNX runtime import to use 'onnxruntime-web' for consistency across detection and OCR modules - ([3baedc8](https://github.com/koharu-rs/koharu/commit/3baedc84fc3f5b026f8f17459d2adef54089df9c))
- Optimize OCR processing logic in OCRPanel for improved text extraction - ([73a0753](https://github.com/koharu-rs/koharu/commit/73a0753e0b8c9b0d42d849083b0dfd470050ee96))
- Update image handling in components to use imagePath instead of image for improved file management - ([484aa8e](https://github.com/koharu-rs/koharu/commit/484aa8e6a31067326730fb61b7c77f78504484b6))
- Streamline Canvas component by removing redundant stage reference and adding inpaint layer reference - ([bf50a44](https://github.com/koharu-rs/koharu/commit/bf50a44018168294359577dfc0ace6bf0f00fbc6))
- Add tauri-plugin-fs for file system access and update dependencies in package.json and Cargo.lock - ([2d737b6](https://github.com/koharu-rs/koharu/commit/2d737b6689950699f1885e63ff7df9bb9900cd46))
- Remove bugy wheel event handler from Canvas component to streamline functionality - ([b9e0fad](https://github.com/koharu-rs/koharu/commit/b9e0fad913177d7d5a0555f93a454d307617f577))
- Improve layout and responsiveness of main components, remove unused window size hook - ([eb05d12](https://github.com/koharu-rs/koharu/commit/eb05d124ead639cff11a8e3773389e946d3ffd15))
- Update inference triggers in DetectionPanel and OCRPanel, and adjust imageSrc handling in Topbar - ([1ecc74e](https://github.com/koharu-rs/koharu/commit/1ecc74e63668f2b7535f4f97f8db7c5828d49082))
- Remove imageSrcHistory and related logic from canvas store - ([4af1b4a](https://github.com/koharu-rs/koharu/commit/4af1b4a727be64cbc77e5d8f0960eaf4594e08e8))
- Remove unused execution providers from model initialization - ([edc2ada](https://github.com/koharu-rs/koharu/commit/edc2ada6cf09b814c76ae367e322114cd0134984))
- Extract canvas logic into hooks and utils - ([3e454ae](https://github.com/koharu-rs/koharu/commit/3e454ae223ec249fe74161f52a98fc483498bf5e))
- Use available parallelism for intra-threads in model sessions - ([843b0ac](https://github.com/koharu-rs/koharu/commit/843b0acf360d1f26b4edd1265480efa24d1dd88f))
- Use konva-react - ([7bd4739](https://github.com/koharu-rs/koharu/commit/7bd473972a17fa4068982c0148720f47b500ba34))
- Update tool selection and improve topbar icon imports - ([1a8356a](https://github.com/koharu-rs/koharu/commit/1a8356a1d8b7a83dff933d7bc75bfdca270022d3))
- Improve scale control component structure and functionality - ([9aca40f](https://github.com/koharu-rs/koharu/commit/9aca40f580e6c4ad1535cec159cadebd7765d741))
- Update project structure and dependencies - ([f896aa1](https://github.com/koharu-rs/koharu/commit/f896aa11c4a23f75c20ee4c73260f662fea446b6))
- Remove execution output from validation cell in detection notebook - ([aced59d](https://github.com/koharu-rs/koharu/commit/aced59d9c362961a1f49d134a09f32dd59887551))

### 📚 Documentation

- Update README to include browser usage information - ([3c19aa4](https://github.com/koharu-rs/koharu/commit/3c19aa4fadef9862a57a632f62ee29a0344a7329))
- Update README to include instructions for enabling CUDA acceleration - ([6405f90](https://github.com/koharu-rs/koharu/commit/6405f9065956cf0541e271b9a05db593aa942015))
- Update README to include CUDA acceleration instructions and remove obsolete guidance - ([e5ad5a2](https://github.com/koharu-rs/koharu/commit/e5ad5a2ffa11a4466b2a4432f444c6d0a6b814a1))
- Add CUDA acceleration feature instructions to README - ([fc6ee3a](https://github.com/koharu-rs/koharu/commit/fc6ee3adb83b1b5c52d78a6dc033855864642b90))
- Add instructions for creating a debug build in README - ([b2412c7](https://github.com/koharu-rs/koharu/commit/b2412c7a251b80a55f70bf749c09c8897ddd4b38))
- Add Tauri prerequisites installation instructions to README - ([1ef16ef](https://github.com/koharu-rs/koharu/commit/1ef16efe205661f881ccff91eddfb498b566e832))
- Update workflow steps and model references in README - ([8c267b8](https://github.com/koharu-rs/koharu/commit/8c267b856fc07e1a3c9e6afa2966194a391bcbec))
- Add LaMa inpainting model to the models section of README - ([434c249](https://github.com/koharu-rs/koharu/commit/434c249f0459dafc8c5059a73031e33b32caacbe))
- Add Discord support note and fix punctuation in development status note - ([c5c1d31](https://github.com/koharu-rs/koharu/commit/c5c1d31cd73675c21842ae2f755ccd30cf5b5919))
- Add note about development status and issue reporting in README.md - ([c97b9dc](https://github.com/koharu-rs/koharu/commit/c97b9dc2d07304c4429feab3fcae9550656247c5))
- Update workflow section to use checklist format - ([5e8b6aa](https://github.com/koharu-rs/koharu/commit/5e8b6aa95df1d553011535e8941ca127ee33368a))
- Update README with preview section and download instructions - ([16a2704](https://github.com/koharu-rs/koharu/commit/16a27047762630e37ed7f8132fb2c860e441cecc))

### ⚡ Performance

- Use multi-thread wasm - ([a0b1863](https://github.com/koharu-rs/koharu/commit/a0b18636789ae564552a84c0cf74d20c5ae6a678))

### 🎨 Styling

- Simplify function calls and improve readability in DetectionPanel and Topbar components - ([bb26b56](https://github.com/koharu-rs/koharu/commit/bb26b56bb5942c443e317e5e90deb84d0e0040f4))
- Update height handling in OCRPanel and TranslationPanel for better layout consistency - ([a60a294](https://github.com/koharu-rs/koharu/commit/a60a2940b24dc896483c54734a5679929cc63895))
- Simplify button component in TranslationPanel for cleaner code - ([c0d1ac4](https://github.com/koharu-rs/koharu/commit/c0d1ac4fef3f109074ac4d9f50b45bdf44949b6e))
- Refine scale adjustment increments in ScaleControl for smoother user experience - ([597a7f2](https://github.com/koharu-rs/koharu/commit/597a7f2c45cd86e33fcdd52e7f3a0535137657bd))
- Adjust height and overflow handling in OCRPanel and TranslationPanel for improved layout - ([dc8adb3](https://github.com/koharu-rs/koharu/commit/dc8adb3bfa3e8bcb838026de8001331123c35c3c))
- Update Canvas component layout for improved alignment and overflow handling - ([6e58b52](https://github.com/koharu-rs/koharu/commit/6e58b52fb50bd8b10e47bb9920789979da129559))
- Increase width of Tools component and adjust layout in main application for improved usability - ([a6c74e2](https://github.com/koharu-rs/koharu/commit/a6c74e2d302e2b2f566dd33f74b7c6af7f901b83))
- Update SplashScreen component with new design and branding elements - ([8ec1e2d](https://github.com/koharu-rs/koharu/commit/8ec1e2df1b9bb2cebdebbbd9a50eb9792af4c61f))

### 🧪 Testing

- Add mask processing and saving functionality in main.rs - ([dbff208](https://github.com/koharu-rs/koharu/commit/dbff208f6bf88e8e55b15f2908eab107072189df))

### ⚙️ Miscellaneous Tasks

- Bump version to 0.1.1 - ([c732e9b](https://github.com/koharu-rs/koharu/commit/c732e9b132d76f47bfd95174a7cc1d9e794ed7e1))
- Add prefix for windows bundle - ([df25f5e](https://github.com/koharu-rs/koharu/commit/df25f5e7909500d1bb1489b15447f7751ca218df))
- Fix version - ([35af04a](https://github.com/koharu-rs/koharu/commit/35af04aa414318827915e5cc974968a81896ab5d))
- Fix windows bundle - ([040f942](https://github.com/koharu-rs/koharu/commit/040f942a84e515f2dca4b6a71c9cc8e1f764566b))
- Add distDir and output configuration to next.config.ts - ([9c8e278](https://github.com/koharu-rs/koharu/commit/9c8e2784592dd5ddc4d8a04e7da7408012fd372a))
- Trigger build - ([d7e4270](https://github.com/koharu-rs/koharu/commit/d7e42707ffa514f81b95dd80d18dc34115c77009))
- Test bundle - ([d590e08](https://github.com/koharu-rs/koharu/commit/d590e085efb228ed1158a13e0b891d86c4c994c1))
- Use workspace dependencies - ([3cbcb60](https://github.com/koharu-rs/koharu/commit/3cbcb60a4bb12b871380db9639fde688a78ef837))
- Add example for lama - ([2771e07](https://github.com/koharu-rs/koharu/commit/2771e07aef21d078755d4423f2a4a32e4f10dc74))
- Add example for manga-ocr - ([8c8d3b3](https://github.com/koharu-rs/koharu/commit/8c8d3b38b2abddcb5634767f23740811fc93ab0f))
- Format members list in Cargo.toml for consistency - ([4760ae3](https://github.com/koharu-rs/koharu/commit/4760ae33568591844e98090e22772d04bd197a88))
- Add example for ctd - ([93fec31](https://github.com/koharu-rs/koharu/commit/93fec3176e3859d73ba3bb2d30cad351d7dec8b4))
- Add sub modules - ([31b311b](https://github.com/koharu-rs/koharu/commit/31b311b1c588ed5fc83730dff01a2ee58babaa83))
- Update deps - ([5ce4cb8](https://github.com/koharu-rs/koharu/commit/5ce4cb85716ab9ee3dcdb8fdfe4d48e4870a98c7))
- Add icon for web - ([9075183](https://github.com/koharu-rs/koharu/commit/90751831624026c5620a91e135ec3a391af020e0))
- Add 'use client' directive to inpaint.ts - ([2661f4d](https://github.com/koharu-rs/koharu/commit/2661f4d7a95f8dce53cb7054320c88efc2ea6af4))
- Update dependencies and configuration files - ([3f0debc](https://github.com/koharu-rs/koharu/commit/3f0debccb27d1f7ace3216d2db3e73836ea3c288))
- Update dependencies to latest versions in bun.lock and package.json - ([24a7057](https://github.com/koharu-rs/koharu/commit/24a7057b40346536ea0bdeeada7ab28b1bcd0da5))
- Add web deployment - ([f554269](https://github.com/koharu-rs/koharu/commit/f554269af29100dea1430dcb36c9e8792312d2c0))
- Remove splashscreen window configuration and related initialization logic - ([84dd59d](https://github.com/koharu-rs/koharu/commit/84dd59d7a1aeee6d168a30ff3df212dd8e53f338))
- Update API settings documentation and improve placeholder text in form inputs - ([160375b](https://github.com/koharu-rs/koharu/commit/160375b461471aba363d3a8ef2ffb18d24285864))
- Replace textarea with TextArea component in TranslationPanel for consistency - ([6a2fcfd](https://github.com/koharu-rs/koharu/commit/6a2fcfd81e5746e99ffa9cc259c890566b629277))
- Conditionally render inpaint image based on selected tool - ([741abac](https://github.com/koharu-rs/koharu/commit/741abac5edd9d6ece9ae4eda77a033ac5f725a3a))
- Remove unused download button from topbar - ([de0bdae](https://github.com/koharu-rs/koharu/commit/de0bdaec6863c53bba4fc406cabc937846f1b326))
- Adjust logging level for event loop runner to Error - ([7333db0](https://github.com/koharu-rs/koharu/commit/7333db002c68710251dd041e1b295b361c33beae))
- Remove loading spinner from splash screen - ([d59ddd7](https://github.com/koharu-rs/koharu/commit/d59ddd7a5e282b199cd5da84d274dec9863288c8))
- Remove unused dependencies from Cargo.lock - ([67c36ac](https://github.com/koharu-rs/koharu/commit/67c36acb52596c0b0b4ad448460b5c18244b5603))
- Update workspace members and add .gitattributes for language detection - ([cf993f0](https://github.com/koharu-rs/koharu/commit/cf993f0afd3946819767b4074b301858d9e97c97))
- Cleanup - ([1a893b9](https://github.com/koharu-rs/koharu/commit/1a893b98b76d1472726d67f6306c6fa9a1c8e5e3))
- Use re-upload models - ([9848e54](https://github.com/koharu-rs/koharu/commit/9848e54fb96a1b5286dab9709aef966ef7198fff))
- Remove obsolete Paperspace credentials from example env file - ([16c0fcd](https://github.com/koharu-rs/koharu/commit/16c0fcd509885c08f4f6980b644719b5768787bd))
- Remove obsolete Paperspace automation script - ([8ea2475](https://github.com/koharu-rs/koharu/commit/8ea2475fc850b4dc4cbafaabe9c2b204a6a6807e))
- Restructure files - ([0f9dd41](https://github.com/koharu-rs/koharu/commit/0f9dd417f4bd8e937ca39ab166c3578cc8a9963a))
- Improve splashscreen - ([1e57d9a](https://github.com/koharu-rs/koharu/commit/1e57d9ad2d5b6d8c3252d23ef7288d8b40cb81ce))
- Update deps - ([47504af](https://github.com/koharu-rs/koharu/commit/47504af1f027ca1ef0f8507ee6f3855c58237082))
- Add test batch - ([b75caa6](https://github.com/koharu-rs/koharu/commit/b75caa63ecea8afcc06ad8ad6adb528d617359d6))
- Inference python scripts - ([4f0ac89](https://github.com/koharu-rs/koharu/commit/4f0ac89c8d6a654aa2e3d0ab85d16d0529426214))
- Rename model_path to model in CLI arguments for consistency - ([32ecf9d](https://github.com/koharu-rs/koharu/commit/32ecf9d22a1c7dd36c5e8f2633b989d3abac6aba))
- Set default feature to CUDA in Cargo.toml - ([e1796fd](https://github.com/koharu-rs/koharu/commit/e1796fd1b6846aa98d28af1fdc1d5802b59d864b))
- Move execution provider initialization to main function - ([fa63522](https://github.com/koharu-rs/koharu/commit/fa63522fee3f45e0959ab8be752ecd440c0451c7))
- Cleanup lama inference code - ([58f9df5](https://github.com/koharu-rs/koharu/commit/58f9df504d85618bed8e7e0cd4bf8694556b3944))
- Switch to a generic dotenv file ([#4](https://github.com/koharu-rs/koharu/issues/4)) - ([7a82465](https://github.com/koharu-rs/koharu/commit/7a824652e56b4ee2f733770720b2f71cc970ef5b))
- Remove unused useRef import in canvas component - ([e2cc9cb](https://github.com/koharu-rs/koharu/commit/e2cc9cba33fbb39c66310b6cc5ed59eb5d7239a7))
- Add tag trigger for versioned releases in build workflow - ([efc5114](https://github.com/koharu-rs/koharu/commit/efc51148cc41bb6cad4d971c36279ef1990473dd))
- Update publish workflow to trigger on version tags only - ([475be6c](https://github.com/koharu-rs/koharu/commit/475be6c030b73c323e4a48d4d4dc571a9c882fc4))
- Update macOS and Windows platform specifications in build configuration - ([cfe146c](https://github.com/koharu-rs/koharu/commit/cfe146cd237a0fb99b5bab4fa672655abd3b3e1f))
- Add "prettier-plugin-tailwindcss" and format - ([94690ee](https://github.com/koharu-rs/koharu/commit/94690ee21f994d44e933d670fb185fe4293fa966))
- Auto-trigger inference when imageSrc changes - ([ee1cea3](https://github.com/koharu-rs/koharu/commit/ee1cea351ded5ff7b9bda3c1d400829856a8157a))
- Rename job from publish-tauri to build-tauri in workflow - ([0fe3615](https://github.com/koharu-rs/koharu/commit/0fe36159e94fb21dbfebdf2251923964c7070c93))
- Add workflow for PR - ([2edcd4e](https://github.com/koharu-rs/koharu/commit/2edcd4e40b6aee5a54e5bae5510196cb9eaa085e))
- Update README and configuration for Windows setup and Tauri CLI dependencies - ([580b3f3](https://github.com/koharu-rs/koharu/commit/580b3f369b41fce136d3ec001fc629ad5e802d33))
- Upload portable executable - ([1bd1416](https://github.com/koharu-rs/koharu/commit/1bd141646082efa63197cdd0b71a3b4125685dca))
- Add rust cache - ([b12e77d](https://github.com/koharu-rs/koharu/commit/b12e77d33a1fb13ae7d8e12fe9f47fc7b79a2a16))
- Tauri just output the executable file - ([488c688](https://github.com/koharu-rs/koharu/commit/488c688475182e93195d19974a254c11a72241d2))
- Add prettier - ([50f8002](https://github.com/koharu-rs/koharu/commit/50f800242f77a68f0e8a6202fd378917075de1ea))
- Update dependencies to latest versions - ([5f949f1](https://github.com/koharu-rs/koharu/commit/5f949f1bf137976793b45036225c5dfdca456d06))
- Reorganize README structure and add models section - ([05d65f9](https://github.com/koharu-rs/koharu/commit/05d65f937ed6432a90583559b6ba20cd37858fb9))
- Update @types/react and vite to latest versions - ([09a9301](https://github.com/koharu-rs/koharu/commit/09a9301f7dc8e506f9f6244738fc56c2a2a91eca))
- Update dependencies to specific versions in bun.lock - ([f6b6f69](https://github.com/koharu-rs/koharu/commit/f6b6f6979f7c05dc37290b0202fb1d14520edc2e))

### Pref

- Use rwlock - ([cad2f74](https://github.com/koharu-rs/koharu/commit/cad2f742094885156d7b6af955c951837dd11ea6))

### Wip

- Add inpaint inference - ([4641857](https://github.com/koharu-rs/koharu/commit/4641857bf71faac327e92a48fcc0e6a4478cca98))
- Add ocr to web - ([a80b61b](https://github.com/koharu-rs/koharu/commit/a80b61b54f07926d3b8081105546f178ba22f399))


<!-- generated by git-cliff -->

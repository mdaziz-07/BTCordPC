# Initial license audit

The [source](https://github.com/TeamBitChord/BitChord-PC/tree/36bc8d4d158772dfaee53840d02e828d2913e8a2) supplies the React interface, desktop icon, shared protocol and tests under its GPLv3 project license. The root LICENSE preserves that text. The ICO and PNG derive from reference/desktop/build/icon.png via the Tauri icon command.

Preserve reference/app/src/playback/automix/{LICENSE,NOTICE.md}. That directory credits David Finnegan's AGPLv3 AutoMix and identifies Essentia.js as AGPLv3. Review GPLv3 §13, AGPLv3 network source obligations, upstream modifications, dependency notices and distribution terms before release. Provide corresponding source for both repos at the exact revisions and the scripts and locks needed to build the combined work.

|Model from app/public/models|SHA-256|Review|
|---|---|---|
|beat_this_final0_q8.onnx|7801f9c1adfd5ff193f37ececa3320bf1fda1ddee2bf7de341cea4c25ffd0acd|Upstream notice describes MIT checkpoint weights. Verify export provenance and include attribution.|
|vocals_umxhq_int8.onnx|a2be987b55a29bc149d3a6ae99b08175d81f85ee292a8ea21f96c3a473bc94cb|Verify open-unmix weight license and training dataset restrictions independently.|

Inventory transitive Rust and JS licenses, icon rights, DM Sans and third-party media/service terms before approving distribution. This preliminary review does not establish release clearance.

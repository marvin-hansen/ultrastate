# Rocq proof record of `examples/vsr`

The Rocq gate writes this file again after each claim that Rocq accepts. `ultrastate_receipts check` compares it with the checkout.

## Claims

compared, nothing is proved: the translation agrees with the TLA+ specification on 78783 cases.

The specification is written in TLA+, and the Rocq text is its translation. The comparison shows that the two agree on the cases it counts, at the constants of the configurations it names, and claims nothing for other cases.

Rocq accepted each claim closed, or resting on listed axioms alone. A claim rests on the files it names, every file of the shared library, the version of Rocq, the listed axioms and the list of refused errors; the comparison also on the version of `tla-rs`. It is known while none of them changes.

- Comparison of 284 `start`, 8000 `states`, 70499 `steps`: Module `BoundedSeq.tla`, `VsrCluster.tla`, `VsrReplica.tla`, `VsrSpec.tla`; Proof `config/Three.cfg`, `config/TwoBuggy.cfg`, `out/Exec.v`, `out/Spec.v`, `proof.txt`

## Sources

- Module `BoundedSeq.tla`: `3147ada1b02c5c034ace11a1317f39d411e446cbe13e7365ad71b60e16ba8f34`
- Module `VsrCluster.tla`: `0e5b3cb5c74561767d5437f0672fc659d340b74157fa7c8b3d95604fb5f38bd4`
- Module `VsrReplica.tla`: `5422806085cb1a9a6a1178f14822fb5f384851d83dc928e1c8d18e3b4fe95e76`
- Module `VsrSpec.tla`: `cfb079100322772313db6ef08dcf0f5d56ac1513531c3f9a3afdfdfd6185a3cb`
- Proof `config/Three.cfg`: `f3b660e922e858692dcdc31a00cb0ff506183e64cac92f0800c15c9a74157ee5`
- Proof `config/TwoBuggy.cfg`: `ba2084cb744d873ef7161177949fcc9a5ce1a032a32b1d27bcfdb667f7f56a9b`
- Proof `out/Exec.v`: `ed3ffc9bf08a5c8b7ee6f1b10f25fd6a9ef35d47228331b8cc9ea2c0655bf4b6`
- Proof `out/Spec.v`: `3a055bf58779541e54e514173707d2dc55619e80a9d8af1ca4963a9cb09f2854`
- Proof `proof.txt`: `145d16d811af6db4e8170021819dd725b0279e7ce3c57c8dbe752b27964161e8`
- Library `Cluster.v`: `ee4e0404e010594dc3f901643bdb800d245d8366120afcd21904ca3b1ae210d4`
- Library `Finite.v`: `13cba747edf9e7e46f83ceabe1ef153cfc38b4a9981493360243ce2bb13aa82a`
- Library `Majority.v`: `2476cafef0c68928d5851938034532c4dbd585abd28cf1655a24ff52485a2b4c`
- Library `Ranges.v`: `8eab7e549fab2dcdef987eaea19993aa4f3aae141bdb849ea34b977419ec3462`
- Library `Sequences.v`: `1486105c39287c773c6c5a45cdf18dc27651d2fecd1a21b73c956cad67f13005`
- Library `Tables.v`: `4ef61fb9ede0a9a6467634ebb1bc6060578c526d14cb1e5c9723b2b6147ee40c`
- Library `Tactic.v`: `af0a544b9ed577bd640aaf86daaebb943258080f3cae20ba3bc9890d1b5ae848`
- Library `Update.v`: `bf0e1fb66a49b1b3cef05861e82414e7ac8a39052ebab96bcb98906e289a6f14`
- Version `rocq`: `9.3.1`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Axioms `rocq-axioms.txt`: `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`
- Refused errors `conformance/refused/rocq.txt`: `7ccd52c18a1ce166174c17222e655aa8aba77080d9de32db7b24faea19685cfa`

Content: c38ba576fda91fa9accabf8b4acb0ef2546b7f372059be6955ce80bca8b6bf99

# Rocq proof record of `examples/paxos/paxos_multi`

The Rocq gate writes this file again after each claim that Rocq accepts. `ultrastate_receipts check` compares it with the checkout.

## Claims

compared, nothing is proved: the translation agrees with the TLA+ specification on 118288 cases.

The specification is written in TLA+, and the Rocq text is its translation. The comparison shows that the two agree on the cases it counts, at the constants of the configurations it names, and claims nothing for other cases.

Rocq accepted each claim closed, or resting on listed axioms alone. A claim rests on the files it names, every file of the shared library, the version of Rocq, the listed axioms and the list of refused errors; the comparison also on the version of `tla-rs`. It is known while none of them changes.

- Comparison of 325 `start`, 12000 `states`, 105963 `steps`: Module `BoundedSeq.tla`, `ParliamentCluster.tla`, `ParliamentLegislator.tla`, `ParliamentSpec.tla`; Proof `config/ThreeBuggy.cfg`, `config/Two.cfg`, `config/TwoBallots.cfg`, `out/Exec.v`, `out/Spec.v`, `proof.txt`

## Sources

- Module `BoundedSeq.tla`: `3147ada1b02c5c034ace11a1317f39d411e446cbe13e7365ad71b60e16ba8f34`
- Module `ParliamentCluster.tla`: `55d6e2ef23cacf5bb3588c73e81281dfaa624297d3fa7cb2b362b0e374dd134d`
- Module `ParliamentLegislator.tla`: `8126cf8f0eb106bbdd5297ec37149a7b0ec30745f3fdbfefd28c8dd2fe19d319`
- Module `ParliamentSpec.tla`: `41bb037d98317ce7b88de1500ce3171cb5bd75b494d5e1fedd3a015950a21a84`
- Proof `config/ThreeBuggy.cfg`: `80678fad2b7fba50da21738d94d564580dce72abf2af2ed697f21d15b0977d3b`
- Proof `config/Two.cfg`: `583ee732105d5bf91a07dbf7cb060439d37a07b808b2b6f3d7d1746a13c6ec6a`
- Proof `config/TwoBallots.cfg`: `4bfff8a2cf88f7cf4c580889c153a1db4030bc660babf90af48eed0036cbd9f0`
- Proof `out/Exec.v`: `5d4e9d49af3d5d22eecd42f70514792a43ba9a6b3ebebf92fb967f0d984069ca`
- Proof `out/Spec.v`: `3c04e81d842bbb69b2e7398ee0a0bf9f7eb42c6c6fba5ef814c4c022f49cd533`
- Proof `proof.txt`: `64a3aec82308560e2d0e55760329ded0b6a7274cc86d1eb09c07ef88f85c34e4`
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
- Refused errors `conformance/refused/rocq.txt`: `cb13227a895974392377d24c9eca0024df9ecb067ebb2f883dbbc4b9202df3e1`

Content: 0126789a34ff487a9cef2e422be5623cead88b997ba424f6d370e10ab1d60acc

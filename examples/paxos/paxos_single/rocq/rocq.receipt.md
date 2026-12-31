# Rocq proof record of `examples/paxos/paxos_single`

The Rocq gate writes this file again after each claim that Rocq accepts. `ultrastate_receipts check` compares it with the checkout.

## Claims

not proved: no theorem, 8 lemmas; the translation agrees with the TLA+ specification on 117046 cases.

The specification is written in TLA+, and the Rocq text is its translation. The comparison shows that the two agree on the cases it counts, at the constants of the configurations it names, and claims nothing for other cases.

Rocq accepted each claim closed, or resting on listed axioms alone. A claim rests on the files it names, every file of the shared library, the version of Rocq, the listed axioms and the list of refused errors; the comparison also on the version of `tla-rs`. It is known while none of them changes.

- Comparison of 301 `start`, 12000 `states`, 104745 `steps`: Module `Consensus.tla`, `FiniteSetTheorems.tla`, `Folds.tla`, `Functions.tla`, `NaturalsInduction.tla`, `SynodCluster.tla`, `SynodInvariant.tla`, `SynodPriest.tla`, `TLAPS.tla`, `Voting.tla`, `WellFoundedInduction.tla`; Proof `config/ThreeBuggy.cfg`, `config/Two.cfg`, `config/TwoDecrees.cfg`, `out/Exec.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`, `out/inv/TypeOK_votes.v`, `proof.txt`
- Lemma `L_BeginInv_1_SendBeginBallot` by `out/attempt2/L_BeginInv_1_SendBeginBallot.v`: Proof `Facts.v`, `out/Crush.v`, `out/Inv.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/BeginInv_1.v`, `out/inv/BeginInv_2.v`, `out/inv/BeginInv_3.v`, `out/inv/BeginInv_4.v`, `out/inv/BeginInv_5.v`, `out/inv/LedgerInv_1.v`, `out/inv/LedgerInv_2.v`, `out/inv/LedgerInv_3.v`, `out/inv/LedgerInv_4.v`, `out/inv/OutcomeChosen_all.v`, `out/inv/OutcomeInv_2.v`, `out/inv/PromiseInv_all.v`, `out/inv/SlipInv_1.v`, `out/inv/SlipInv_2.v`, `out/inv/SlipInv_3.v`, `out/inv/SlipInv_4.v`, `out/inv/SlipInv_5.v`, `out/inv/SlipInv_6.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`, `out/inv/TypeOK_votes.v`, `out/inv/VotedInv_1.v`, `out/inv/VotedInv_2.v`
- Lemma `L_LedgerInv_1_TryNewBallot` by `out/attempt1/L_LedgerInv_1_TryNewBallot.v`: Proof `Facts.v`, `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/LedgerInv_1.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`, `out/inv/TypeOK_votes.v`
- Lemma `L_OutcomeInv_2_SendSuccess` by `out/attempt2/L_OutcomeInv_2_SendSuccess.v`: Proof `Facts.v`, `out/Crush.v`, `out/Inv.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/BeginInv_1.v`, `out/inv/BeginInv_2.v`, `out/inv/BeginInv_3.v`, `out/inv/BeginInv_4.v`, `out/inv/BeginInv_5.v`, `out/inv/LedgerInv_1.v`, `out/inv/LedgerInv_2.v`, `out/inv/LedgerInv_3.v`, `out/inv/LedgerInv_4.v`, `out/inv/OutcomeChosen_all.v`, `out/inv/OutcomeInv_2.v`, `out/inv/PromiseInv_all.v`, `out/inv/SlipInv_1.v`, `out/inv/SlipInv_2.v`, `out/inv/SlipInv_3.v`, `out/inv/SlipInv_4.v`, `out/inv/SlipInv_5.v`, `out/inv/SlipInv_6.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`, `out/inv/TypeOK_votes.v`, `out/inv/VotedInv_1.v`, `out/inv/VotedInv_2.v`
- Lemma `L_PromiseInv_all_NextBallot` by `out/attempt1/L_PromiseInv_all_NextBallot.v`: Proof `Facts.v`, `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/PromiseInv_all.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`, `out/inv/TypeOK_votes.v`
- Lemma `L_SlipInv_2_LastVote` by `out/attempt2/L_SlipInv_2_LastVote.v`: Proof `Facts.v`, `out/Crush.v`, `out/Inv.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/BeginInv_1.v`, `out/inv/BeginInv_2.v`, `out/inv/BeginInv_3.v`, `out/inv/BeginInv_4.v`, `out/inv/BeginInv_5.v`, `out/inv/LedgerInv_1.v`, `out/inv/LedgerInv_2.v`, `out/inv/LedgerInv_3.v`, `out/inv/LedgerInv_4.v`, `out/inv/OutcomeChosen_all.v`, `out/inv/OutcomeInv_2.v`, `out/inv/PromiseInv_all.v`, `out/inv/SlipInv_1.v`, `out/inv/SlipInv_2.v`, `out/inv/SlipInv_3.v`, `out/inv/SlipInv_4.v`, `out/inv/SlipInv_5.v`, `out/inv/SlipInv_6.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`, `out/inv/TypeOK_votes.v`, `out/inv/VotedInv_1.v`, `out/inv/VotedInv_2.v`
- Lemma `L_TypeOK_nodes_NextBallot` by `out/attempt1/L_TypeOK_nodes_NextBallot.v`: Proof `Facts.v`, `out/Crush.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`, `out/inv/TypeOK_votes.v`
- Lemma `L_VotedInv_1_SendVoted` by `out/attempt2/L_VotedInv_1_SendVoted.v`: Proof `Facts.v`, `out/Crush.v`, `out/Inv.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/BeginInv_1.v`, `out/inv/BeginInv_2.v`, `out/inv/BeginInv_3.v`, `out/inv/BeginInv_4.v`, `out/inv/BeginInv_5.v`, `out/inv/LedgerInv_1.v`, `out/inv/LedgerInv_2.v`, `out/inv/LedgerInv_3.v`, `out/inv/LedgerInv_4.v`, `out/inv/OutcomeChosen_all.v`, `out/inv/OutcomeInv_2.v`, `out/inv/PromiseInv_all.v`, `out/inv/SlipInv_1.v`, `out/inv/SlipInv_2.v`, `out/inv/SlipInv_3.v`, `out/inv/SlipInv_4.v`, `out/inv/SlipInv_5.v`, `out/inv/SlipInv_6.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`, `out/inv/TypeOK_votes.v`, `out/inv/VotedInv_1.v`, `out/inv/VotedInv_2.v`
- Lemma `P_OutcomeChosen` by `out/attempt1/P_OutcomeChosen.v`: Proof `Facts.v`, `out/Crush.v`, `out/Inv.v`, `out/Spec.v`, `out/Terms.v`, `out/inv/BeginInv_1.v`, `out/inv/BeginInv_2.v`, `out/inv/BeginInv_3.v`, `out/inv/BeginInv_4.v`, `out/inv/BeginInv_5.v`, `out/inv/LedgerInv_1.v`, `out/inv/LedgerInv_2.v`, `out/inv/LedgerInv_3.v`, `out/inv/LedgerInv_4.v`, `out/inv/OutcomeChosen_all.v`, `out/inv/OutcomeInv_2.v`, `out/inv/PromiseInv_all.v`, `out/inv/SlipInv_1.v`, `out/inv/SlipInv_2.v`, `out/inv/SlipInv_3.v`, `out/inv/SlipInv_4.v`, `out/inv/SlipInv_5.v`, `out/inv/SlipInv_6.v`, `out/inv/TypeOK_net.v`, `out/inv/TypeOK_nodes.v`, `out/inv/TypeOK_votes.v`, `out/inv/VotedInv_1.v`, `out/inv/VotedInv_2.v`

## Sources

- Module `Consensus.tla`: `c5c181338db9d7489da158daaead6e8ed47b91ca5802f64ecab02dfd379f8e21`
- Module `FiniteSetTheorems.tla`: `484bf0f9ab6a69ef45f7282f7f92dcf1e6ae139e44117b0d5a4427635818e773`
- Module `Folds.tla`: `aa59063fd600bb640b2ae24dc85ef770277ef5bf7955092b76b8b471790086da`
- Module `Functions.tla`: `b54ff63b7c76c327525c17c188d5f9f5e53d92f3fd701f5e2ba54f0f54391063`
- Module `NaturalsInduction.tla`: `08f52420cdaaf11292ed366782b5ce5b596bb7cbe789526a1cfd8806dbf98624`
- Module `SynodCluster.tla`: `e4f598565228b6761bca6a1fa87069e6761d85485c295209ac5e1be72c845ad3`
- Module `SynodInvariant.tla`: `921767ab6b7c4cf702e90e6744703a67032ab6cf5e6496fde3e7bae67354788f`
- Module `SynodPriest.tla`: `7c9a5fa565e23fc55d508e5cfa3e26d456d3ef62172f1c82146c4a7ac1f84832`
- Module `TLAPS.tla`: `168d7c1606062b35451f465c464f1d3cf609e4ca75b45f07c698cc748b2d1540`
- Module `Voting.tla`: `636453a0291c87ba29d5fa768aef77e6bb58fdab22a088250224a93cdf1138d9`
- Module `WellFoundedInduction.tla`: `6f2f274c2e987d1edcf004d8e37b053f1f82b912e66d6a51bae0af8012ddcbec`
- Proof `Facts.v`: `096ae35ad3dd0b66c9d4d99a170aa0b7e502fef8c171d9496e88d1360a6ee006`
- Proof `config/ThreeBuggy.cfg`: `cd072c145c373f5aac75c5503f08fd0573be50aadd3b62cb8d5634067334d31c`
- Proof `config/Two.cfg`: `69ee936237f1469a8c8d3abacc20c896a313f60194a746c4904a435f34f045b2`
- Proof `config/TwoDecrees.cfg`: `1a10c9738fa5b84d574d2ae0b545a0bc8d97f4b69e8e4d592088d0c67c0562dc`
- Proof `out/Crush.v`: `ad8546e6031fba6a4192395661bdb54f1786ce99d46a717f7e2e6803a0bf7492`
- Proof `out/Exec.v`: `95d459d0b6696795c890ee8984e4f4d051b1e6a96e11447f907627e18f275ac4`
- Proof `out/Inv.v`: `b79addbc055d89135b3effcedc717e29124153c47f1f40250bc2c402c9373680`
- Proof `out/Spec.v`: `760597132377df7cc2c7c84cbb0fa8b2e26b3109ad207176a7f83d0f281109d7`
- Proof `out/Terms.v`: `327c65908e687badf4ddf506d9065e9ebeb4e600364c3f5cd41dfb13b605c35f`
- Proof `out/attempt1/L_LedgerInv_1_TryNewBallot.v`: `caf42e439b373b628c450cd79220182787310a83c7e8d15b5be86a2b2e06e706`
- Proof `out/attempt1/L_PromiseInv_all_NextBallot.v`: `8c79b90e66599153fa1902322b1028f37baabe548c53a7bfc7fed5f9893389a3`
- Proof `out/attempt1/L_TypeOK_nodes_NextBallot.v`: `3461be84819543b810deadf589a172fff800ecb2226e618007246f5158d1939a`
- Proof `out/attempt1/P_OutcomeChosen.v`: `315f5fc76c5911a5e309e591faf20dafbf69e3f0ea0d1194222e64483e33c160`
- Proof `out/attempt2/L_BeginInv_1_SendBeginBallot.v`: `4d8ead2787733977a5e403be2c58e4effdd3f459aab3f77b91b0bcc91c62aa5c`
- Proof `out/attempt2/L_OutcomeInv_2_SendSuccess.v`: `fbc4346a4e28b31f580b92645497b5ce1427f8baffcb477c2345147d8be66378`
- Proof `out/attempt2/L_SlipInv_2_LastVote.v`: `8814fb8a0cb2068285af3910a790134123e7b4282550838742b12f0334894248`
- Proof `out/attempt2/L_VotedInv_1_SendVoted.v`: `dad2f7ef766460f475bdca52c220de490659fad0038190385de6aec802090a74`
- Proof `out/inv/BeginInv_1.v`: `da54b24e3b4476a4c7ef74b3ff04ba3f3bc1f2c884f43ef08012e29d9760b4ab`
- Proof `out/inv/BeginInv_2.v`: `7856d06b39e6a82d3e24f396f3fc203b3602a905a41943e32f08e4a38efc32b0`
- Proof `out/inv/BeginInv_3.v`: `ab8576693f4f50bddb5a1a88d701e658deb0d557d32690100814cd956103e11d`
- Proof `out/inv/BeginInv_4.v`: `b5da6ecf9e5054a6de8b8fc90bbf77e0de744feadb379fd25d91611fa7256717`
- Proof `out/inv/BeginInv_5.v`: `5ac49039a2023bdf9cc96659acb82af462bbb91086e4fd9f5abddac986650dc3`
- Proof `out/inv/LedgerInv_1.v`: `43ce88ec05346234fb2b21936fff41e383ad12c5ac407a820d1396bc178df322`
- Proof `out/inv/LedgerInv_2.v`: `5c83ac848493069af885709e0fd5571a8b47dfa10a73c0d40f4f355cc6ec7e46`
- Proof `out/inv/LedgerInv_3.v`: `d26d9e13426959be8f47508a9a173c6f45484442b17ea023a591bff4d5a9b38e`
- Proof `out/inv/LedgerInv_4.v`: `0e9e6d7855888de53019c9834a7d5d5bdcac00df3b1bebcd22e2ed3d2553a3d8`
- Proof `out/inv/OutcomeChosen_all.v`: `266f5cfc144f9a2d66f9d0eb9a7f4d77d0f0e067d28c4181cad751d57119f13a`
- Proof `out/inv/OutcomeInv_2.v`: `b3b88a1e0562dcef7569854970bd2ea8c7304e57e15da36996f5d180cc967cfc`
- Proof `out/inv/PromiseInv_all.v`: `8b97213ab59584d176cf467d622c3acd26b82f3d6cfc8cf04106913430772461`
- Proof `out/inv/SlipInv_1.v`: `48881bca4d2596942b061fff9a6eb0d800f6868668d496a6a89bdef020cb6d82`
- Proof `out/inv/SlipInv_2.v`: `a32e8bd2c9066a2162fe292359f9fdf39a3f4b33f4c54d6f96f6710ba1f75b8c`
- Proof `out/inv/SlipInv_3.v`: `0fcf212e3b02eb19ff72055139bac6b17cca7d7e08ffbbcce029e4bdd8544c1c`
- Proof `out/inv/SlipInv_4.v`: `a7daaf2dbe942632f5e0f02c280e6509cad5dff2f2057499fe34e8b4946845cf`
- Proof `out/inv/SlipInv_5.v`: `d93c28ae22fda6c9fd369123f3c494d92d9d59261017f5fdcc0cc837cf1ad84a`
- Proof `out/inv/SlipInv_6.v`: `7d4578954f98f25900dbdf79aa6d683bba8f391a7c17983d5d5ff6091e1d7c6c`
- Proof `out/inv/TypeOK_net.v`: `a471b8e8bae78f8fd3b89c7f64da28d688604624d56e975eff2386868d595280`
- Proof `out/inv/TypeOK_nodes.v`: `7bbef467bb0b163187aec158301e6b9ffd8e993f7918301a366f5b6c9c6c5e91`
- Proof `out/inv/TypeOK_votes.v`: `bd3ae7af73cf9b1c01336ea6ae0e49300262244a11fa8f60e4abe45aae6159c3`
- Proof `out/inv/VotedInv_1.v`: `bd9bb1f1bc60562cc3db7fef939ad095a4a31ef7f1e82dc0d70c28118265f51c`
- Proof `out/inv/VotedInv_2.v`: `9ac38236e05278a854712e35229d01e630d012c9fc8afba6ecdf8277afdeab96`
- Proof `proof.txt`: `b7ded6aa8572d1e75bedb7ead95a89b29f286b685fe38aa58529dd962b55780a`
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

Content: 8f145b7c73eac4c38e24e2b8c194826d9fb0b8568cfb6da752c1e8e788615907

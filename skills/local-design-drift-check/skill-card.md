# skill-card: local-design-drift-check

Deterministic drift checking for estate UI: a surface is checked against its own design lock and token system, and findings are tiered must / drift / taste with a numeric score. Covers Slint theme usage and web CSS. Use before calling UI work done, when auditing a screen for generic-default creep ("AI slop"), or when a redesign must prove it stayed inside the lock. Adapted clean-room from broom-design's checker concept, ad-design-engine's signature registry, and the DSH design_lint rule style (design-skills review, 2026-12-09). This skill is the method and the checker's contract; the checker itself is carried with the skill in `checker/` (see below).

- content_label: sfw
- audit: unaudited
- eval: dataset=absent benchmark=none
- signature: oms=absent
- category_state: pre-spine

```json
{
  "estate": {
    "audit": {
      "date": "2026-12-18",
      "verdict": "unaudited"
    },
    "category_state": "pre-spine",
    "content_label": "sfw",
    "environment": {
      "flake": "present",
      "lock": "committed",
      "verification": "unverified"
    },
    "eval": {
      "benchmark": "none",
      "dataset": "absent"
    },
    "served_from": "qompass-skill-index/2",
    "signature": {
      "oms": "absent"
    },
    "skill_md_sha256": "cef3049b26541aea4a458d0d8930979d15b4339aa2b37f75230e165ce814fe1f"
  },
  "files": [
    {
      "digest": "sha256:cef3049b26541aea4a458d0d8930979d15b4339aa2b37f75230e165ce814fe1f",
      "size": 5886,
      "uri": "skill://local-design-drift-check/SKILL.md"
    },
    {
      "digest": "sha256:56177d70c2ce9d1eca4ce30b1f4209b0c82d4a8c62f5d22cb827ded91a36fc96",
      "size": 70,
      "uri": "skill://local-design-drift-check/checker/.git/COMMIT_EDITMSG"
    },
    {
      "digest": "sha256:28d25bf82af4c0e2b72f50959b2beb859e3e60b9630a5e8c603dad4ddb2b6e80",
      "size": 21,
      "uri": "skill://local-design-drift-check/checker/.git/HEAD"
    },
    {
      "digest": "sha256:715ae00a079755b02f36839623a1955060fae490eaeb944ea590fe6e40c94155",
      "size": 135,
      "uri": "skill://local-design-drift-check/checker/.git/config"
    },
    {
      "digest": "sha256:85ab6c163d43a17ea9cf7788308bca1466f1b0a8d1cc92e26e9bf63da4062aee",
      "size": 73,
      "uri": "skill://local-design-drift-check/checker/.git/description"
    },
    {
      "digest": "sha256:0223497a0b8b033aa58a3a521b8629869386cf7ab0e2f101963d328aa62193f7",
      "size": 478,
      "uri": "skill://local-design-drift-check/checker/.git/hooks/applypatch-msg.sample"
    },
    {
      "digest": "sha256:1f74d5e9292979b573ebd59741d46cb93ff391acdd083d340b94370753d92437",
      "size": 896,
      "uri": "skill://local-design-drift-check/checker/.git/hooks/commit-msg.sample"
    },
    {
      "digest": "sha256:e0549964e93897b519bd8e333c037e51fff0f88ba13e086a331592bf801fa1d0",
      "size": 4726,
      "uri": "skill://local-design-drift-check/checker/.git/hooks/fsmonitor-watchman.sample"
    },
    {
      "digest": "sha256:81765af2daef323061dcbc5e61fc16481cb74b3bac9ad8a174b186523586f6c5",
      "size": 189,
      "uri": "skill://local-design-drift-check/checker/.git/hooks/post-update.sample"
    },
    {
      "digest": "sha256:e15c5b469ea3e0a695bea6f2c82bcf8e62821074939ddd85b77e0007ff165475",
      "size": 424,
      "uri": "skill://local-design-drift-check/checker/.git/hooks/pre-applypatch.sample"
    },
    {
      "digest": "sha256:f9af7d95eb1231ecf2eba9770fedfa8d4797a12b02d7240e98d568201251244a",
      "size": 1643,
      "uri": "skill://local-design-drift-check/checker/.git/hooks/pre-commit.sample"
    },
    {
      "digest": "sha256:d3825a70337940ebbd0a5c072984e13245920cdf8898bd225c8d27a6dfc9cb53",
      "size": 416,
      "uri": "skill://local-design-drift-check/checker/.git/hooks/pre-merge-commit.sample"
    },
    {
      "digest": "sha256:ecce9c7e04d3f5dd9d8ada81753dd1d549a9634b26770042b58dda00217d086a",
      "size": 1374,
      "uri": "skill://local-design-drift-check/checker/.git/hooks/pre-push.sample"
    },
    {
      "digest": "sha256:4febce867790052338076f4e66cc47efb14879d18097d1d61c8261859eaaa7b3",
      "size": 4898,
      "uri": "skill://local-design-drift-check/checker/.git/hooks/pre-rebase.sample"
    },
    {
      "digest": "sha256:a4c3d2b9c7bb3fd8d1441c31bd4ee71a595d66b44fcf49ddb310252320169989",
      "size": 544,
      "uri": "skill://local-design-drift-check/checker/.git/hooks/pre-receive.sample"
    },
    {
      "digest": "sha256:e9ddcaa4189fddd25ed97fc8c789eca7b6ca16390b2392ae3276f0c8e1aa4619",
      "size": 1492,
      "uri": "skill://local-design-drift-check/checker/.git/hooks/prepare-commit-msg.sample"
    },
    {
      "digest": "sha256:a53d0741798b287c6dd7afa64aee473f305e65d3f49463bb9d7408ec3b12bf5f",
      "size": 2783,
      "uri": "skill://local-design-drift-check/checker/.git/hooks/push-to-checkout.sample"
    },
    {
      "digest": "sha256:44ebfc923dc5466bc009602f0ecf067b9c65459abfe8868ddc49b78e6ced7a92",
      "size": 2308,
      "uri": "skill://local-design-drift-check/checker/.git/hooks/sendemail-validate.sample"
    },
    {
      "digest": "sha256:8d5f2fa83e103cf08b57eaa67521df9194f45cbdbcb37da52ad586097a14d106",
      "size": 3650,
      "uri": "skill://local-design-drift-check/checker/.git/hooks/update.sample"
    },
    {
      "digest": "sha256:ceb6223e27badf3710421d40739aa832bf0710c3769c8bdfd700474e95bd701e",
      "size": 6282,
      "uri": "skill://local-design-drift-check/checker/.git/index"
    },
    {
      "digest": "sha256:6671fe83b7a07c8932ee89164d1f2793b2318058eb8b98dc5c06ee0a5a3b0ec1",
      "size": 240,
      "uri": "skill://local-design-drift-check/checker/.git/info/exclude"
    },
    {
      "digest": "sha256:dff4125b1efbf3d1c759e4dc3ebd6b2a5d40090ad6759ed110cb43e186dde1a9",
      "size": 423,
      "uri": "skill://local-design-drift-check/checker/.git/logs/HEAD"
    },
    {
      "digest": "sha256:dff4125b1efbf3d1c759e4dc3ebd6b2a5d40090ad6759ed110cb43e186dde1a9",
      "size": 423,
      "uri": "skill://local-design-drift-check/checker/.git/logs/refs/heads/main"
    },
    {
      "digest": "sha256:217ad476e1c271d5fa016913b8a550de46d6ca0bbf0550525b49b6cb602df084",
      "size": 365,
      "uri": "skill://local-design-drift-check/checker/.git/objects/09/b33f5e18c40376833a3374c0dd94d14ce32873"
    },
    {
      "digest": "sha256:752c46f32f154edf01764ff7e981aaa85aaad91ce0b7e9362c546190002f0bcb",
      "size": 443,
      "uri": "skill://local-design-drift-check/checker/.git/objects/09/b52b93133619b3ba2c883ae11dfed0f7bbbaf9"
    },
    {
      "digest": "sha256:a29487aa018d52f108b93c62e9bac159f92ffc70a1b170b5a6fcda72f11837cf",
      "size": 574,
      "uri": "skill://local-design-drift-check/checker/.git/objects/0a/8a01e5cc7c1cce3b90c378590044bbc5e5ada7"
    },
    {
      "digest": "sha256:6d17749a26c5b5dcd931a66b4a814f95a1f7142551f95eba9595f0264b263236",
      "size": 58,
      "uri": "skill://local-design-drift-check/checker/.git/objects/0f/b88a3f7317e4cbfaac60179a27139886564dc2"
    },
    {
      "digest": "sha256:ba9906b27844d49a69f33ef635fdfa97df9cb49bdcd31a5af431cf2476f8b96c",
      "size": 4040,
      "uri": "skill://local-design-drift-check/checker/.git/objects/0f/c9f949845d5d39847b1962554dba4c347ab56c"
    },
    {
      "digest": "sha256:8d7eb98d26d22f3d8b3688fc88219f28fb833c1b261d60329429c1a3fa4b8aa7",
      "size": 112,
      "uri": "skill://local-design-drift-check/checker/.git/objects/10/32d6ea1012a457841c8ee1882ceb74fe38cf08"
    },
    {
      "digest": "sha256:03905af3ef1a0e0ac6a090ed305e95e4ff9e9baf0312af58773a241185a9f733",
      "size": 77,
      "uri": "skill://local-design-drift-check/checker/.git/objects/11/4de192ee82c95fcf04456874064f005bd25670"
    },
    {
      "digest": "sha256:0224ad8211341c25d5de9a7a9af5f14b0c5f75d71cf7fc7ddda3a5383031d8b4",
      "size": 64,
      "uri": "skill://local-design-drift-check/checker/.git/objects/18/e6f8798835ba6ca1e13cba9b0945d742c04fad"
    },
    {
      "digest": "sha256:965a93cbadf028f8b31c5391c33724a89c1f2dc81fe015680fd4c44d26a7010d",
      "size": 228,
      "uri": "skill://local-design-drift-check/checker/.git/objects/1a/1ad5beb81acbabb2707556105357cfff441f7d"
    },
    {
      "digest": "sha256:03ff8495636437409322ff74944cc250e2e654b2fbfd94afc81654c13f5a261b",
      "size": 146,
      "uri": "skill://local-design-drift-check/checker/.git/objects/1e/c84d2477a83b7f901f57df201549e8a292c4c3"
    },
    {
      "digest": "sha256:d34c496f739d40a7fa92bd476cdb9c403513fa6525127fa638fa6c340e84ff7e",
      "size": 84,
      "uri": "skill://local-design-drift-check/checker/.git/objects/23/f55391193d743cd5aa8a212eb29ca871775ea2"
    },
    {
      "digest": "sha256:4c51f2e358b0c67a35e3b655797dabcfafd7a0435fd9e67bf5d5a9626eb2024d",
      "size": 88,
      "uri": "skill://local-design-drift-check/checker/.git/objects/28/bd750993fd5709a2081702844574c8f3f668d9"
    },
    {
      "digest": "sha256:7643e6904011fc7c8b40dcb372a781e7eb8c8d5fbf87560e365660158ee5791b",
      "size": 85,
      "uri": "skill://local-design-drift-check/checker/.git/objects/2d/58a32b584a029d76b8b0ce89f3c4a446b9e26a"
    },
    {
      "digest": "sha256:de88501cf689572ba8d2797d543883543cd2a3d9965745d5f132857cfad8e468",
      "size": 118,
      "uri": "skill://local-design-drift-check/checker/.git/objects/2e/57edb59b7c820dccd316f0da72ee4696ac42a1"
    },
    {
      "digest": "sha256:e4285d0ac9f6822e031f51bfb8875a8078b8c93c7e736b5dd9513b9a6edfcb37",
      "size": 85,
      "uri": "skill://local-design-drift-check/checker/.git/objects/31/25cb556297078960139658f33b396f7430e7e4"
    },
    {
      "digest": "sha256:03352afa946006bb33fcf35bcbc6821dce6c450425e0a86b8b848feb0b0edc11",
      "size": 416,
      "uri": "skill://local-design-drift-check/checker/.git/objects/34/053670b3eafdab5015391fd41a0535d8e5927b"
    },
    {
      "digest": "sha256:e403345f077ae243ff2b5a901ae1467b2c14f72c80573c7ed3f025366b57df5a",
      "size": 85,
      "uri": "skill://local-design-drift-check/checker/.git/objects/37/eed4be55c6bbf83cea85f9419508bffda8f36e"
    },
    {
      "digest": "sha256:99f97e91a67a7019765a90bd58a266c3a0a7e890e9cd5f0201565010c5cea0ec",
      "size": 1233,
      "uri": "skill://local-design-drift-check/checker/.git/objects/3a/1ff1bd6ab35a376afabf4a70f3fc925725316f"
    },
    {
      "digest": "sha256:14f3239b11e8e93206a9f5eeda23dfd9ebeaeaa20bcf6ee50273449bbe966d39",
      "size": 4025,
      "uri": "skill://local-design-drift-check/checker/.git/objects/3c/2777d6eb8b8ade87ea05a8b6f18c856b4111d0"
    },
    {
      "digest": "sha256:6f071ba9853252aafb26379d9dcf51c642ddd7b556cd909601ba4cf0ce1f9ad9",
      "size": 3116,
      "uri": "skill://local-design-drift-check/checker/.git/objects/3c/485a9f2ecdfa25dd9b30ac2163b6098b36ba80"
    },
    {
      "digest": "sha256:452921637111b7107554dc768ee60bd503ae52ab54c296d4477e421b61490228",
      "size": 215,
      "uri": "skill://local-design-drift-check/checker/.git/objects/3f/4e0144c86058726dd5345aebeb9c03d8145fa2"
    },
    {
      "digest": "sha256:91e0427d702a0ea681f20c700e0ee578abc0816cdc5a5ced92694a8a5cf1591c",
      "size": 399,
      "uri": "skill://local-design-drift-check/checker/.git/objects/43/d906e520babac2b3ba6a56ea185c42bfa71c82"
    },
    {
      "digest": "sha256:332481245274c2db8097291920d81485beb31396de113e14cdd87c9cb55227f0",
      "size": 118,
      "uri": "skill://local-design-drift-check/checker/.git/objects/46/fc4ac7225672fd3cc15dcb312a18f407ce3ee0"
    },
    {
      "digest": "sha256:6badee38aa55cc7902fd047b075601a1411a5aa3d719ef43d099304a66107aff",
      "size": 85,
      "uri": "skill://local-design-drift-check/checker/.git/objects/4b/eb8289d583f30786310d8237d2820c69ae0f18"
    },
    {
      "digest": "sha256:1a55f15adc69fdeb0143667731bfe6cb7344b0bf2f9065b16e51772962dba045",
      "size": 315,
      "uri": "skill://local-design-drift-check/checker/.git/objects/4c/23c01900aaaf2a557e0e8c2ca65e803fde5e18"
    },
    {
      "digest": "sha256:f2f58452c358b196fff9fd77337d730d0f175c8c47776588b98f8ce18fbefa89",
      "size": 2069,
      "uri": "skill://local-design-drift-check/checker/.git/objects/4c/2bfcbda44427ed901d841c0ce0779f34a09cfc"
    },
    {
      "digest": "sha256:2b022890e7f9522f0e8336562f7675f6e8871e7bfcd28a5a062c7d67ea6ef74f",
      "size": 94,
      "uri": "skill://local-design-drift-check/checker/.git/objects/4f/eef5e807b567310f5163cf5613638db25c775f"
    },
    {
      "digest": "sha256:470f14fefd9620194a85914d54c7c92b568daf3ee4468da3bbda615bb26ff374",
      "size": 167,
      "uri": "skill://local-design-drift-check/checker/.git/objects/5a/8de65a5d0dae93c76edeafac4989d70e546189"
    },
    {
      "digest": "sha256:48fd6362319ef1b976294091d3976e773c41acf35d196ef4e9d424bde6480a2b",
      "size": 90,
      "uri": "skill://local-design-drift-check/checker/.git/objects/5f/05f3efd23ce34b0ba91651a416899a097d0ed7"
    },
    {
      "digest": "sha256:c9b76c115f896ed8148d60a1d032dfc2696d62d33a758faf4ad93522aba1681a",
      "size": 54,
      "uri": "skill://local-design-drift-check/checker/.git/objects/60/51f6e12f1fa522f7590a8f909598b39457af94"
    },
    {
      "digest": "sha256:e6eb8c26b392476d67c1d622890927ddbed102e7b709c79d09d257ee7e83ba86",
      "size": 572,
      "uri": "skill://local-design-drift-check/checker/.git/objects/66/848b17eb130df3a2661c69bdce95c32c5f7da2"
    },
    {
      "digest": "sha256:0b88b2a5c5ab8e2290a129fd1dba7ef8031fce699b512f2ff4cfa3e51a0f9c81",
      "size": 85,
      "uri": "skill://local-design-drift-check/checker/.git/objects/6f/411895a92a2f6f64d3f4a8ac3815349fe3d5ce"
    },
    {
      "digest": "sha256:41697d558b1e23e6297d87910fdde05a89036de0d00cfc223e12d1ce1154f5d4",
      "size": 173,
      "uri": "skill://local-design-drift-check/checker/.git/objects/78/2bbd027517310c53a537082350641a2f4a3f45"
    },
    {
      "digest": "sha256:85a1bd63f6902b1a4e0c2aeaab0ffd51007196bb1ced4bd214fd77bff5eb6f28",
      "size": 89,
      "uri": "skill://local-design-drift-check/checker/.git/objects/7c/348e3db5613394291e59b9b528e98da5d1c386"
    },
    {
      "digest": "sha256:7d8250aaf0edf8ed81a9b45140b793c24cf0b41d2cbc885aa74096b6eb54bc96",
      "size": 554,
      "uri": "skill://local-design-drift-check/checker/.git/objects/7d/fd11daa7c8f2529d4a3699777aebde741c7a5f"
    },
    {
      "digest": "sha256:57582480d596a565395cfdd8e4f6cb7f2ae6016cf6482f290038d5cbb61c5e7f",
      "size": 552,
      "uri": "skill://local-design-drift-check/checker/.git/objects/81/4151af34c19d92040cda4643a78313066a4be6"
    },
    {
      "digest": "sha256:4bb1f34024f04895b2adc95288f89f5aaf6b7b03a7d21f522355b5147aec2edb",
      "size": 208,
      "uri": "skill://local-design-drift-check/checker/.git/objects/86/9abb0c56cf878044d55f9e1cbae8a9f63ad671"
    },
    {
      "digest": "sha256:ebb4610cc596ef15a62cba0f5db2fa5ef778cbf63dcf7246a8e9094cc8f28758",
      "size": 58,
      "uri": "skill://local-design-drift-check/checker/.git/objects/87/60ece82ddd74bebbe50ba42f5ee029f054972c"
    },
    {
      "digest": "sha256:a9eac42b6254642d76469a6eb0aadb24ec23a89b1d3b21b8f456fba882beec71",
      "size": 85,
      "uri": "skill://local-design-drift-check/checker/.git/objects/8a/649fcb214e9c4c7594d602ff426fb032e6b1f4"
    },
    {
      "digest": "sha256:1c167c1ac11f03930da662c9072e73a2834e685a547b213da5db9f116ba2ed2e",
      "size": 103,
      "uri": "skill://local-design-drift-check/checker/.git/objects/90/97851a6f4280632549a77a017ebd82476fc655"
    },
    {
      "digest": "sha256:7ced239d99c343aa91116fce09702c2639f8f418f646c94b5438039822443db6",
      "size": 212,
      "uri": "skill://local-design-drift-check/checker/.git/objects/94/8b654594c6ed343de72fb48b1b1cff2aae9a88"
    },
    {
      "digest": "sha256:46b4abb2bdd0d996c72f28e2f8e5f77e334ec2a859d8ef21c2593380be7479c3",
      "size": 105,
      "uri": "skill://local-design-drift-check/checker/.git/objects/95/783982e6cd18d41e6e71de987db0fe2649f3df"
    },
    {
      "digest": "sha256:6f34480d321d8f7560fbcbf452e60992821870c5b1cb77ad157a69dd741aef19",
      "size": 85,
      "uri": "skill://local-design-drift-check/checker/.git/objects/96/6312af377f514336e76e406de2cef147f82310"
    },
    {
      "digest": "sha256:b98e911accf264b10593477265692aebf45ed9f3e5b8c8f71cb38648f099cfd7",
      "size": 88,
      "uri": "skill://local-design-drift-check/checker/.git/objects/97/f48573f6fd418f8865930452c76fc564f8630f"
    },
    {
      "digest": "sha256:9a9e7339a3819d0f9f595af915db46818134466572d44261f77980e08540128e",
      "size": 1049,
      "uri": "skill://local-design-drift-check/checker/.git/objects/99/99d927840977ca95afece58ee0bd563e9ac29a"
    },
    {
      "digest": "sha256:3269b5b42748aa7ae697fba4239c6a20d8c01c476909d502bddf5efc7ed61ac5",
      "size": 117,
      "uri": "skill://local-design-drift-check/checker/.git/objects/9b/7e7b6e616dc10ecaeb4774ad7f1adcb1dacf56"
    },
    {
      "digest": "sha256:ce4a6c7f6427687554f5cc8a2bfab66561d53c2d1455b8c56ac736ff77b6b2b1",
      "size": 45,
      "uri": "skill://local-design-drift-check/checker/.git/objects/a3/bd49d2109d118de6b67cc6eec965144fc6af9c"
    },
    {
      "digest": "sha256:f4ddfb7626f1f45fd75bbcecd06f9860ac18e736ca8fb987cb61cea311a2c6c4",
      "size": 130,
      "uri": "skill://local-design-drift-check/checker/.git/objects/a5/aef4e4147da644e91807fb020d5153c0d4561a"
    },
    {
      "digest": "sha256:04c7db45ddf38ee36c44128ce9d53b084bcceaf59fa9cc022ee5317bf70c6b5c",
      "size": 2553,
      "uri": "skill://local-design-drift-check/checker/.git/objects/a6/daf13d7a5c711187b73fad4f30930632e83935"
    },
    {
      "digest": "sha256:1655a9f4c0d1fd97fc3134a97233c626978bb1fe684e3d0df4bc8518dcee43c6",
      "size": 170,
      "uri": "skill://local-design-drift-check/checker/.git/objects/a8/b6b67c7efe4a3546a61057c70b0f6bf004dad6"
    },
    {
      "digest": "sha256:fd8f8d3717eb3eecf83d0598b210d24f06b220c6ecf3277ca363eb48cebe2453",
      "size": 594,
      "uri": "skill://local-design-drift-check/checker/.git/objects/a9/82cdde13ad5c4a57bbcf66b488d8a7a7167b71"
    },
    {
      "digest": "sha256:b69b0213e445c664ff4d0cb1945dbe906cbf316515e72614d208dc28844899ce",
      "size": 93,
      "uri": "skill://local-design-drift-check/checker/.git/objects/a9/ac3d592644083d2fc6fd58c344c9a66e4634c5"
    },
    {
      "digest": "sha256:a132059c4de59cf770db46561986c9d2d343a9926aea1f65e15f2a338e6ae461",
      "size": 137,
      "uri": "skill://local-design-drift-check/checker/.git/objects/a9/df0c58e4265a24dadf424d2a83a30d028bcf4d"
    },
    {
      "digest": "sha256:0bce4c6ce20a9726445529e8635a7e16ea8005ec00de064c1d8288f17a2ab147",
      "size": 149,
      "uri": "skill://local-design-drift-check/checker/.git/objects/aa/7873c6ad53a2b2809b0c986c2c1e2f3a357cb3"
    },
    {
      "digest": "sha256:56ba59b84792448b05b91e07ecb6d7d8e3eb65e58424edf561182afa0bd3c8b1",
      "size": 316,
      "uri": "skill://local-design-drift-check/checker/.git/objects/ab/45db0a2351d7554e88a11d954b28fce8b1db09"
    },
    {
      "digest": "sha256:648ccda668f14dae0b3c9ac7b40d9b1e3877e8c0c3d832c34429852c7e0477fc",
      "size": 55,
      "uri": "skill://local-design-drift-check/checker/.git/objects/b4/456fa7a3ebe011ed849bab82fbee4ce05e687d"
    },
    {
      "digest": "sha256:d8c461ce73fe39ab66f759a700c54fe99a0afe7d94a4e7da29676c160237d67f",
      "size": 117,
      "uri": "skill://local-design-drift-check/checker/.git/objects/b5/0811f99589cccf091dcb26ea91eddf02daae04"
    },
    {
      "digest": "sha256:483f9483c961c18b649c8075432dcc966a249153b06f2f2ce444b73e20efea03",
      "size": 4722,
      "uri": "skill://local-design-drift-check/checker/.git/objects/b6/3e9a33af7bb7c85428c675d970ef9570ae4c01"
    },
    {
      "digest": "sha256:cdbcf729740c4c6ce747d96166e344b5914e7a6b981f0cb3b62438e02fec51a4",
      "size": 50,
      "uri": "skill://local-design-drift-check/checker/.git/objects/bf/b73331b059ca6f7e2facd8c2e8a9a5a57f6922"
    },
    {
      "digest": "sha256:87750708e8b9c8234df41c79ddce21a4ec6c9dc6756b28bb7e1e3e260753e2f7",
      "size": 255,
      "uri": "skill://local-design-drift-check/checker/.git/objects/c6/2f41ef628f73307b8ef3464cd239fd30517162"
    },
    {
      "digest": "sha256:529d893763c0c19ee4131d1f60b12406e060a014ba2e16517ccea846974d74d3",
      "size": 4491,
      "uri": "skill://local-design-drift-check/checker/.git/objects/c7/addef4e73857356783cc2ee6f192feef968818"
    },
    {
      "digest": "sha256:3063d71b18acf97a66745297268f26a4833f7d3efff62d418e945b3b723ad53a",
      "size": 181,
      "uri": "skill://local-design-drift-check/checker/.git/objects/c7/ed2b38326534c1477ca0da15c0efd7d45c620c"
    },
    {
      "digest": "sha256:c8ee8d4a58c1afadf365452fde48c696c9f3313095805433cb597c46f9f04f9c",
      "size": 49,
      "uri": "skill://local-design-drift-check/checker/.git/objects/ca/79616d2de68c1f6f4dff12bd4b3ed227556a38"
    },
    {
      "digest": "sha256:8e20245957896a235df6245965f7a81e3e22abe70680547c77b5dd8d8cddf9ff",
      "size": 89,
      "uri": "skill://local-design-drift-check/checker/.git/objects/ce/6e43de0069b92a51361f2340199c4e90e0bd6c"
    },
    {
      "digest": "sha256:3f9a05da430f099dd22e3ceef740fc8d2facdcb97b8eae1873ca81ad5bcc37a6",
      "size": 233,
      "uri": "skill://local-design-drift-check/checker/.git/objects/d7/95a8977b43080a818e49227fa82a6b2b9c4ee3"
    },
    {
      "digest": "sha256:c328ea171d30e36ea21604d87ac51cf7d639621489c27d8fa34026e0afaf531b",
      "size": 78,
      "uri": "skill://local-design-drift-check/checker/.git/objects/df/3b5bdde2fd7db7c6e904050171e723562b9c81"
    },
    {
      "digest": "sha256:6b0d36fe1ee3ecd1be91bfa84d282c881332876723f3b77c11b4a4ef2ed274f2",
      "size": 3396,
      "uri": "skill://local-design-drift-check/checker/.git/objects/e8/4ef7ab1314a8880045fb815463d1beb2c5bfed"
    },
    {
      "digest": "sha256:325570476b377b362f8e06f3d318cf9092266f70078a2d62f8a3b85bff3fa745",
      "size": 85,
      "uri": "skill://local-design-drift-check/checker/.git/objects/e9/01c51160fa675628e3b2c40a44c4e90394fd5e"
    },
    {
      "digest": "sha256:440207357613710539551b13ee054a80201b0019398218b8e5b91a5a5c18fe54",
      "size": 23,
      "uri": "skill://local-design-drift-check/checker/.git/objects/ea/8c4bf7f35f6f77f75d92ad8ce8349f6e81ddba"
    },
    {
      "digest": "sha256:dbcfcb505de5cce753f8d4b46aa84fe7978dc85d9cf68e9b3472019155e90e68",
      "size": 137,
      "uri": "skill://local-design-drift-check/checker/.git/objects/ea/c9f7afa4e09dbd50d296d256b609048b38df85"
    },
    {
      "digest": "sha256:30273e2f115ce8cbb82f7fd04685c929b46e311616e59d28a379d69cb66b3bf5",
      "size": 121,
      "uri": "skill://local-design-drift-check/checker/.git/objects/eb/b3dc361cf6ea3649917e62f6e255ac65642422"
    },
    {
      "digest": "sha256:8e9a1f3f511b62abeacaef2347dc4d4955b35167019086998f88476cb90f00bb",
      "size": 231,
      "uri": "skill://local-design-drift-check/checker/.git/objects/ec/8f3b22ff13f08bf252c7ade92f5861ec1bab05"
    },
    {
      "digest": "sha256:dccbc09a9e414fcf0a2fee6a30b0f0050a95dbec7e4094a4899e63665034a996",
      "size": 118,
      "uri": "skill://local-design-drift-check/checker/.git/objects/ed/572aa4362b57b6086224489c2d5289d79cb65d"
    },
    {
      "digest": "sha256:c13ad711f827899990f01f5f23b2443e6e498f480a297080ae860ef2aea6e6f2",
      "size": 99,
      "uri": "skill://local-design-drift-check/checker/.git/objects/f1/3b4cd94798da14b2f0b7dec67c82e5abf0327a"
    },
    {
      "digest": "sha256:ea1bc9ca052d972f77b34c10900fcfca7baf98fc1fe353bf9fc32d366dd422c7",
      "size": 72,
      "uri": "skill://local-design-drift-check/checker/.git/objects/f7/271a4b73a86e15299aa5a265dc953a151a8d0d"
    },
    {
      "digest": "sha256:8c003f5af0d768d3fc39348f142a8d274991070d6c1c086ee98bf9c340f6f88d",
      "size": 1578,
      "uri": "skill://local-design-drift-check/checker/.git/objects/fd/6afccb76b4503d79600b02c6c7223d843d776b"
    },
    {
      "digest": "sha256:ff9afeef4bff37368ae2cc4aea0048a880ed22a5e008e644b738784da1f9dab2",
      "size": 13066,
      "uri": "skill://local-design-drift-check/checker/.git/objects/ff/5e314d22ba32fc41abe7b56b4630c212342637"
    },
    {
      "digest": "sha256:cb61bfc5fdf35e0e650496486241480fef9cc99715958cd8e52694e91c75d8aa",
      "size": 41,
      "uri": "skill://local-design-drift-check/checker/.git/refs/heads/main"
    },
    {
      "digest": "sha256:44c92e3a70ad3307b7056871c2bdb096d8bfa9373f5bf06a79bb6324a20ff2fb",
      "size": 8,
      "uri": "skill://local-design-drift-check/checker/.gitignore"
    },
    {
      "digest": "sha256:eaf4b081543426dddb4ffa2f12c707f805e39cdabaf809d05b5c74e93d04e4c9",
      "size": 162,
      "uri": "skill://local-design-drift-check/checker/Cargo.lock"
    },
    {
      "digest": "sha256:02e8c243f9b61b81fc1e56fa962f52f7b1e9aa06f3af459827c56be897e052ef",
      "size": 585,
      "uri": "skill://local-design-drift-check/checker/Cargo.toml"
    },
    {
      "digest": "sha256:b71239b2ce0ec3daa326e1c1263acc17413f6f983f1bab3168a7baa7b2f2002a",
      "size": 9428,
      "uri": "skill://local-design-drift-check/checker/RECORD.md"
    },
    {
      "digest": "sha256:3c088ba24ef2154e8eb626daa0beba74e1134d7c762b97b59358375e85e7f68f",
      "size": 858,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd01/DESIGN.md"
    },
    {
      "digest": "sha256:7df9d74e8a00fca1f78194a10c1c6fc366348ce2aee22df11c8f280456c6a4ff",
      "size": 39,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd01/app.css"
    },
    {
      "digest": "sha256:3c088ba24ef2154e8eb626daa0beba74e1134d7c762b97b59358375e85e7f68f",
      "size": 858,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd02/DESIGN.md"
    },
    {
      "digest": "sha256:d53d1e4942bca21eb058c18971e2255065c1fd56fa3d9283470f46f85d9496da",
      "size": 34,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd02/app.css"
    },
    {
      "digest": "sha256:3c088ba24ef2154e8eb626daa0beba74e1134d7c762b97b59358375e85e7f68f",
      "size": 858,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd03/DESIGN.md"
    },
    {
      "digest": "sha256:63fbaca21d5f181a48c6937feba371275b5ded5bddf42cab3a5d6314f75e4049",
      "size": 153,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd03/index.html"
    },
    {
      "digest": "sha256:5d4c209f9e03067c9c59c504aa113dd02a2a31658f229b7879aa654c6c023cd9",
      "size": 310,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd04/DESIGN.md"
    },
    {
      "digest": "sha256:0d6ef7137b3483192fe1fcb921c5003246c5b3f94efc8029bcf2dec5e05f1098",
      "size": 65,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd04/tokens.css"
    },
    {
      "digest": "sha256:8380578dc8dfa4f0837fcda58d4958b90ca436ef6fc596ada6b4ba7bf4976841",
      "size": 312,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd05/DESIGN.md"
    },
    {
      "digest": "sha256:749eb9974d1923f3d3f8a2b39067886624a3b5b2f53812516d9d2754e67b0174",
      "size": 51,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd05/app.css"
    },
    {
      "digest": "sha256:d381374c7c694c5408b5af968089d496934dd6206d5358374c3ad252137ffa9c",
      "size": 66,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd05/tokens.css"
    },
    {
      "digest": "sha256:3c088ba24ef2154e8eb626daa0beba74e1134d7c762b97b59358375e85e7f68f",
      "size": 858,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd06/DESIGN.md"
    },
    {
      "digest": "sha256:687ce2fb23051daa805770374fa06e0e82bd711cc6426f2bd2447932dc4524e1",
      "size": 42,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd06/app.css"
    },
    {
      "digest": "sha256:3c088ba24ef2154e8eb626daa0beba74e1134d7c762b97b59358375e85e7f68f",
      "size": 858,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd07/DESIGN.md"
    },
    {
      "digest": "sha256:8f26bf7fa9f4d7f717a22dd73e32a6906a5a9cc9ffd3c6128091b92fa2f56ac5",
      "size": 33,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd07/app.css"
    },
    {
      "digest": "sha256:3c088ba24ef2154e8eb626daa0beba74e1134d7c762b97b59358375e85e7f68f",
      "size": 858,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd08/DESIGN.md"
    },
    {
      "digest": "sha256:72e00a3b3b92f128b35a41f919d651ce662a4211846d4e518722ac7df7584885",
      "size": 124,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd08/app.css"
    },
    {
      "digest": "sha256:1a0b963b998a0d94f623024e8276981447fdf5425e20bc3673bc9fd61ae57255",
      "size": 126,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd08/catalogue.css"
    },
    {
      "digest": "sha256:3eed368fd650ff6476ed8c8ed46a87177045647247d37191f29bd527376cb6ab",
      "size": 151,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd08/catalogue.slint"
    },
    {
      "digest": "sha256:d23d5f6f7a3da007ae941a374a6248a9b24bd26669ca652fe72f6a01616c0703",
      "size": 197,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd08/screen.slint"
    },
    {
      "digest": "sha256:3c088ba24ef2154e8eb626daa0beba74e1134d7c762b97b59358375e85e7f68f",
      "size": 858,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd09/DESIGN.md"
    },
    {
      "digest": "sha256:421b05d8f3a708e44429fbcb8d661c1a375fa5f78ee7c1d6812da4060be57814",
      "size": 130,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd09/app.css"
    },
    {
      "digest": "sha256:e81e77ea6ed89b5ae2ad8241de80298bc1447f0009f5eac6046183b11e7c19fb",
      "size": 84,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd09/screen.slint"
    },
    {
      "digest": "sha256:3c088ba24ef2154e8eb626daa0beba74e1134d7c762b97b59358375e85e7f68f",
      "size": 858,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd10/DESIGN.md"
    },
    {
      "digest": "sha256:d485ef47106e4c593dad27d4ed2c1347f6d1d75e9152b624a5db0535b0025943",
      "size": 88,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd10/screen.slint"
    },
    {
      "digest": "sha256:3c088ba24ef2154e8eb626daa0beba74e1134d7c762b97b59358375e85e7f68f",
      "size": 858,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd11/DESIGN.md"
    },
    {
      "digest": "sha256:d41e9186fc7f659882d4fc71eb2c864f0f629a1c4b1fec341de15072a6a1cf6e",
      "size": 328,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd11/cards.css"
    },
    {
      "digest": "sha256:d381374c7c694c5408b5af968089d496934dd6206d5358374c3ad252137ffa9c",
      "size": 66,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd11/tokens.css"
    },
    {
      "digest": "sha256:3c088ba24ef2154e8eb626daa0beba74e1134d7c762b97b59358375e85e7f68f",
      "size": 858,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd12/DESIGN.md"
    },
    {
      "digest": "sha256:d4da894c0e8619a8ea4112b9a9a92f71d0f0fffa085b9fa4b0a48c988eddf189",
      "size": 29,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd12/app.css"
    },
    {
      "digest": "sha256:3c088ba24ef2154e8eb626daa0beba74e1134d7c762b97b59358375e85e7f68f",
      "size": 858,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd13/DESIGN.md"
    },
    {
      "digest": "sha256:560926b8763dc4d9f4394037ea1e75fa75f6292be6cd67703b6692102deb28b1",
      "size": 42,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/dd13/app.css"
    },
    {
      "digest": "sha256:bd37b5aca16ac83d77a81fac61d4f664ba29945cd11a597e3615a970866d1f31",
      "size": 884,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/p01/DESIGN.md"
    },
    {
      "digest": "sha256:5f0f606fe5757c54fda7f570253b827e8ed07f38f1a6b29f082420bc78e2f420",
      "size": 91,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/p01/host.rs"
    },
    {
      "digest": "sha256:fcfdd2acf2fb7df1e37d6ae45b4d9c393f980104e2f0076c789003adb06ad8bc",
      "size": 856,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/p02/DESIGN.md"
    },
    {
      "digest": "sha256:ab69572a0cb8cd164b9e1eb7031b7f0eb06a91c048ea6ba8c5f27799723805d4",
      "size": 44,
      "uri": "skill://local-design-drift-check/checker/fixture/fail/p02/host.rs"
    },
    {
      "digest": "sha256:0a6c8a7aeb24b4da4eb2693c181f9a40d1001fb5aa649a225077617ddd24e746",
      "size": 935,
      "uri": "skill://local-design-drift-check/checker/fixture/kept/DESIGN.md"
    },
    {
      "digest": "sha256:39550521d9fda81eb7ae31ab676a536dc467d634d1aeb3f5d6a0a5570c6c48f5",
      "size": 224,
      "uri": "skill://local-design-drift-check/checker/fixture/kept/app.css"
    },
    {
      "digest": "sha256:343a387d5b188c35d8810af5a0dbd568ee87ce5791e0970f2202f22403cf488b",
      "size": 167,
      "uri": "skill://local-design-drift-check/checker/fixture/kept/tokens.css"
    },
    {
      "digest": "sha256:6118f73af4f50434ef1d254bfeff67c7871ca6278f2ee6c3695eecd8e0d5b5a0",
      "size": 675,
      "uri": "skill://local-design-drift-check/checker/fixture/noplatform/DESIGN.md"
    },
    {
      "digest": "sha256:526bb581e0c3a1c4b933675ec30de9f94dbb39d3923a42f95014ceaa4e63b37a",
      "size": 67,
      "uri": "skill://local-design-drift-check/checker/fixture/noplatform/app.css"
    },
    {
      "digest": "sha256:955ab3bb286755d04a7ccc433a7cc36b5795aebe4f4c27157e0781d6a24456cf",
      "size": 889,
      "uri": "skill://local-design-drift-check/checker/fixture/pass/DESIGN.md"
    },
    {
      "digest": "sha256:d33653eac9ffe59a135a50759e917f2a0ef44720c2ab6c3ca822ab96d13344e3",
      "size": 234,
      "uri": "skill://local-design-drift-check/checker/fixture/pass/app.css"
    },
    {
      "digest": "sha256:4184c503c65408909a2ca304ba94cb05d0c780e101e0d0952c7da9085653b020",
      "size": 337,
      "uri": "skill://local-design-drift-check/checker/fixture/pass/host.rs"
    },
    {
      "digest": "sha256:b9d3f6987910d3e0c98a0fd75cd393cab21b97584e032fb88a6b0f6070747a79",
      "size": 455,
      "uri": "skill://local-design-drift-check/checker/fixture/pass/screen.slint"
    },
    {
      "digest": "sha256:508239d5b29d7ae860c212345e24d6a6d9a56d94e54afb814e2f41c1da0e61a7",
      "size": 304,
      "uri": "skill://local-design-drift-check/checker/fixture/pass/theme.slint"
    },
    {
      "digest": "sha256:343a387d5b188c35d8810af5a0dbd568ee87ce5791e0970f2202f22403cf488b",
      "size": 167,
      "uri": "skill://local-design-drift-check/checker/fixture/pass/tokens.css"
    },
    {
      "digest": "sha256:f0894c263a8780ef229755674b0d89d39f22591e884b2092e2e83ba2ddaff5bf",
      "size": 2322,
      "uri": "skill://local-design-drift-check/checker/registry.tsv"
    },
    {
      "digest": "sha256:23dc20a175825683aad8545283d7add4e3c29b6e2a61f1184ef07e49331fb743",
      "size": 98,
      "uri": "skill://local-design-drift-check/checker/rust-toolchain.toml"
    },
    {
      "digest": "sha256:17374d8744f8376d302d2ab53902d10f5f75ef0088b7b240a86c096440f3bd8c",
      "size": 7920,
      "uri": "skill://local-design-drift-check/checker/src/lib.rs"
    },
    {
      "digest": "sha256:177751bc148f50f016b7c26699456fcaacaa69ce22221f17732b3aa92debef18",
      "size": 12247,
      "uri": "skill://local-design-drift-check/checker/src/lock.rs"
    },
    {
      "digest": "sha256:f0408eda889debdd26a3ffc092784f90403733ba4f0f5968a49850cb2259bfb9",
      "size": 5502,
      "uri": "skill://local-design-drift-check/checker/src/main.rs"
    },
    {
      "digest": "sha256:0b4214ab08dd038fa15292edd39127e822d62805d7c717cb524865d6e8a7c534",
      "size": 3950,
      "uri": "skill://local-design-drift-check/checker/src/registry.rs"
    },
    {
      "digest": "sha256:184e05ea514661f8c2b224360f9c55cc374357a2293088ea8cc5dc9771258f2b",
      "size": 3093,
      "uri": "skill://local-design-drift-check/checker/src/report.rs"
    },
    {
      "digest": "sha256:fd1e01357eeeaf56fb58aff02ac53906df2da3c50137c1d86ed82d652ee4124d",
      "size": 45285,
      "uri": "skill://local-design-drift-check/checker/src/scan.rs"
    },
    {
      "digest": "sha256:33882f70ba885576eb17bb2dc44a7fe0b19b79e284f75cdf44f0167de043390c",
      "size": 12125,
      "uri": "skill://local-design-drift-check/checker/src/tokens.rs"
    },
    {
      "digest": "sha256:1fa7845dab4618b4cbd5bd632eacf01fc244caf39313e15ad0e8febbd84f55a8",
      "size": 12763,
      "uri": "skill://local-design-drift-check/checker/tests/adversarial.rs"
    },
    {
      "digest": "sha256:6cf9ac2b9b9b94e347a4dd2a9cd6dada19782df725db8f20c9ce0313a0b36246",
      "size": 7711,
      "uri": "skill://local-design-drift-check/checker/tests/validation.rs"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-design-drift-check/flake.lock"
    },
    {
      "digest": "sha256:1851939b965b2d8cb6c2dd630164abf98c594cb97d39f8b25f4c9848a4c438b3",
      "size": 1331,
      "uri": "skill://local-design-drift-check/flake.nix"
    },
    {
      "digest": "sha256:4f40196d3132a87029392593b5191fa40c531a56683c15ad2a0fd044bd5d816f",
      "size": 1071,
      "uri": "skill://local-design-drift-check/references/finding-tiers.md"
    },
    {
      "digest": "sha256:d4dcb4643d3fa8f476024fc679470967cf69f66c548474f421e87deb52cf40a4",
      "size": 2430,
      "uri": "skill://local-design-drift-check/references/signature-starter.md"
    }
  ],
  "frontmatter": {
    "description": "Deterministic drift checking for estate UI: a surface is checked against its own design lock and token system, and findings are tiered must / drift / taste with a numeric score. Covers Slint theme usage and web CSS. Use before calling UI work done, when auditing a screen for generic-default creep (\"AI slop\"), or when a redesign must prove it stayed inside the lock. Adapted clean-room from broom-design's checker concept, ad-design-engine's signature registry, and the DSH design_lint rule style (design-skills review, 2026-12-09). This skill is the method and the checker's contract; the checker itself is carried with the skill in `checker/` (see below).",
    "name": "local-design-drift-check"
  },
  "uri": "skill://local-design-drift-check/SKILL.md"
}
```

# skill-card: local-skill-search

Search the derived skill catalog and NOMINATE candidate skills for a task: the catalog is a sharded artefact generated from the fleet skill census (276 canonical skills), split into SFW and NSFW scopes that are never merged (Bloch law — an NSFW-classified skill never appears in the SFW shard). A search reads a small index plus one to three category shards and returns a ranked nomination list carrying the census's own metadata (name, description, member, side classification, path). This skill nominates only: it never executes, loads, or edits a skill. Zero-dependency Rust tool (skill-catalog). Use when starting a task and the right estate skill is not already known, when several skills are confusable, or when checking whether a capability exists in the fleet at all. Explicitly NOT an MCP tool: no state, no enforcement, no daemon.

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
    "skill_md_sha256": "f9bb8657184f10b3fc33efbcf114bb549e52b118e75904c88fbc5c445867e41d"
  },
  "files": [
    {
      "digest": "sha256:753c2acf46d0b805210df25b68888d681128a068132c6df1d917d92653b8c8fe",
      "size": 157,
      "uri": "skill://local-skill-search/Cargo.lock"
    },
    {
      "digest": "sha256:028c90667ca9dfcfdb9b39570736262521845b8a6486bb0d47162e261b1331bf",
      "size": 312,
      "uri": "skill://local-skill-search/Cargo.toml"
    },
    {
      "digest": "sha256:f9bb8657184f10b3fc33efbcf114bb549e52b118e75904c88fbc5c445867e41d",
      "size": 8486,
      "uri": "skill://local-skill-search/SKILL.md"
    },
    {
      "digest": "sha256:5a2e182d09ca1c71aab61f3b1a290056a9507c10821773455b7211d540051add",
      "size": 2965,
      "uri": "skill://local-skill-search/catalog/nsfw/_index.md"
    },
    {
      "digest": "sha256:e9ae5a6e67433ac368b788cff51697ac6ac977953398aaf63c878f7805e8f5a9",
      "size": 90472,
      "uri": "skill://local-skill-search/catalog/nsfw/catalog.json"
    },
    {
      "digest": "sha256:247fe820588cd5ca031b1f17baee3cc2b0663ed578b6d571fb0351ab79939e13",
      "size": 9009,
      "uri": "skill://local-skill-search/catalog/nsfw/character-animation-1.md"
    },
    {
      "digest": "sha256:9d68d44df616d4848be8a397f90fc2549602efcb5a3ae72aa7800a0a1830505e",
      "size": 785,
      "uri": "skill://local-skill-search/catalog/nsfw/character-animation-2.md"
    },
    {
      "digest": "sha256:d33993ebf00d2a9f41f4b26a6d527d2dbd8e8cea8703243c11454e0c5bd5c769",
      "size": 525,
      "uri": "skill://local-skill-search/catalog/nsfw/code-craft.md"
    },
    {
      "digest": "sha256:cac68eca12dd8c41786bd103d0bf5a5050fdb15d265365e252049da327167ff7",
      "size": 1089,
      "uri": "skill://local-skill-search/catalog/nsfw/extraction-corpus.md"
    },
    {
      "digest": "sha256:d47f797868d69336adc4cca71717aee41c3d39a781efa46109be0a62b3b3aedd",
      "size": 2750,
      "uri": "skill://local-skill-search/catalog/nsfw/fleet-members.md"
    },
    {
      "digest": "sha256:8055c6ea9b1225fbedebacb004e1879dfff6ada184db5cdf1a2ee07f74935e0b",
      "size": 2290,
      "uri": "skill://local-skill-search/catalog/nsfw/game-building.md"
    },
    {
      "digest": "sha256:00e8a63818e907d177554a0a872db8157b30ec5c88405188d45101fa13163844",
      "size": 7499,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-ache.md"
    },
    {
      "digest": "sha256:4e1a00663be67e94b93b7a1857dd82b05d7f987cfc5f5e763049dac19ef66b49",
      "size": 4870,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-ardor.md"
    },
    {
      "digest": "sha256:e6204415af8a23eb360a1b8907a7817c796782408e60b0dfa7d1488c562e0360",
      "size": 4561,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-boudoir-templates.md"
    },
    {
      "digest": "sha256:878fdadd09bccd415c4adeda4de09ae8f451556fc13dbee9b56e850803ffb136",
      "size": 2419,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-cinematic-locked-3d.md"
    },
    {
      "digest": "sha256:1433676eed8cbb8733825a50197421b84bf4fbb70062d3b5c2f1055b804ab8a1",
      "size": 5763,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-cups-measurement.md"
    },
    {
      "digest": "sha256:926af000635bfa1674cb7a5c59da79d7ab473006c8426ff7fbc88037f5d942b2",
      "size": 2015,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-daddy-style.md"
    },
    {
      "digest": "sha256:6d0ea88327eb5162d7a0233037269597d97dd72070d41091377cc55b4b4dd638",
      "size": 2216,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-dialogue-ensemble-scenes.md"
    },
    {
      "digest": "sha256:0c9259b41ac7bbda971590ca5304466bc0447f8cc8ffb0343beb2b2fbb726330",
      "size": 2116,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-drawn-pose-cadence.md"
    },
    {
      "digest": "sha256:4e2862692bfdc664f70bfa33992166d242ade0c44cbef1173e259284f4c737b9",
      "size": 1958,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-emissive-3d.md"
    },
    {
      "digest": "sha256:27b8e83fcc68d4699a4cffd12d5e3044fa3361bb8b09f9185d732ac335e1a88d",
      "size": 4453,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-finish-tranches.md"
    },
    {
      "digest": "sha256:c3cf2948db3b55d3cacd2e322db8baa4fb8b6efc1b374dbf29898c4532f41d03",
      "size": 2933,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-fleet-parametric-builds.md"
    },
    {
      "digest": "sha256:35ca95e7273ab65c9b768f59a55f0727d6ad0ed742ee20d2fc97ff6dd81af7e3",
      "size": 2481,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-frame-exact-long-loop.md"
    },
    {
      "digest": "sha256:3f42143f696a4700bdf35c40785c5e9d8782aac9512865cdd7ca1256c6ea6c71",
      "size": 1945,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-full-cadence-scenes.md"
    },
    {
      "digest": "sha256:8f76174198ee8fd73584af60e95c1291282cbd3847bc1627f571ebd4bbcf1019",
      "size": 1821,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-hands-on.md"
    },
    {
      "digest": "sha256:527bbc3cd2b509aea6fc1837e26095e5fc82cbeace472483d593fa8a11616adc",
      "size": 1720,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-held-cel-animation.md"
    },
    {
      "digest": "sha256:d2a2024df2226ab18e58ff4717e929a8c68078777b17e0991696da5e6523f7ef",
      "size": 2466,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-held-composition-2d.md"
    },
    {
      "digest": "sha256:0d05f2a47e45c415aae3a468d0c27fbbfd093320b68756632a55674d5b98838b",
      "size": 2366,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-house-style-3d-ensemble.md"
    },
    {
      "digest": "sha256:01c8fc1d6a2620c6777f12c9dd08e00bf4a318084be34ceeb8acf9fbfc2b2918",
      "size": 1826,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-image-chain-sequences.md"
    },
    {
      "digest": "sha256:7329774360bb1f701bf9ce824d8e6a1a7bf2319ca26977b632d42f0fb910d760",
      "size": 3421,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-kotama-style.md"
    },
    {
      "digest": "sha256:c0334d42725b9c49316217b37fd2f7eccb6397d5fcc093c2573672bfcce418e5",
      "size": 3266,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-long-cycle-full-cadence.md"
    },
    {
      "digest": "sha256:57d860679312943a074e68688fad692ac8ddc4d74e9828f4f44e53ce4c4cf68d",
      "size": 7261,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-mesmer.md"
    },
    {
      "digest": "sha256:3c3cbc3df51049934aad91b2e612ad866338568f7709cfa9bf6397d823c35557",
      "size": 4307,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-moondeep-animation.md"
    },
    {
      "digest": "sha256:8a42a65299bba03fd568e75a2e95bfa156d3cf72cc086c679e354f19cc72336d",
      "size": 2729,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-moondeep.md"
    },
    {
      "digest": "sha256:a3a5bb7ee1bce2c1fbe2a4c923b06900a3e99723645eac68d25a2831a60e8d13",
      "size": 2376,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-multi-animator-3d-set.md"
    },
    {
      "digest": "sha256:f61a86651d30ba03ea5c07a908f51786765cff13d8fd34f6896e7f5816d349da",
      "size": 4720,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-netorare.md"
    },
    {
      "digest": "sha256:518100dcda8dcf1bdb2311ff8084b121b3893bcddefdacb74b09ed927f62ba44",
      "size": 2103,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-night-school-study.md"
    },
    {
      "digest": "sha256:6f8354635131fe0ba9d3d1a33d94e11e68cfd662ed233f3c37ee4c66f8d33476",
      "size": 2536,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-ntr-corpus.md"
    },
    {
      "digest": "sha256:de07e66cbef4113d2055eefcd9561081d7b2dddb8b6dac7b717ca587cb0a46e2",
      "size": 2626,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-pattern-cards.md"
    },
    {
      "digest": "sha256:ae8933fdec12e810ad6c156a762380502e1d6b185243bf200e42426e02ddf94a",
      "size": 3811,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-phorge-pipeline.md"
    },
    {
      "digest": "sha256:807fa5e52c86874a565711517884793b94ebbaaea003398029432e5f81c300f6",
      "size": 2162,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-pixel-art-micro-loops.md"
    },
    {
      "digest": "sha256:ebe773373a259b7ad6e6f89157502b4268a40ba1fc9dae50c1bf33881243507c",
      "size": 1935,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-pixel-staging.md"
    },
    {
      "digest": "sha256:9c1f8de6a2b972824e2783ffd438527145e72242dc69071bcf4f4aedf31bef2e",
      "size": 2726,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-plate-level-packages.md"
    },
    {
      "digest": "sha256:b122601f6a1cfcfa17f4187871084b810dd916f326ccef2ee0ebb49f92169cd2",
      "size": 1715,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-seamless-micro-loops.md"
    },
    {
      "digest": "sha256:ef23238c4cb227d98c31857849d970d86abdf4bbb14f364f6f4e3bd955976614",
      "size": 2081,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-short-cycle-vignettes.md"
    },
    {
      "digest": "sha256:02307ef6f005205ce2b81f5d1f7cad413f3d709375f69418c6272f13eb41fdea",
      "size": 2355,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-smooth-3d-interpolation.md"
    },
    {
      "digest": "sha256:37744d3b51496a6b13746b53e570fd018f31567d3e818adce97487d95f2bbff1",
      "size": 1929,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-strobe-game.md"
    },
    {
      "digest": "sha256:d738f5c2a205df3cb55f748740524fca60789347cd0d848907fb56e2f9213b83",
      "size": 2215,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-strobe-publish.md"
    },
    {
      "digest": "sha256:c55651c4c582bd54c6ae5ea112a0a0164f7d01f6dfef0c8f57a7a6f76a324eb1",
      "size": 2507,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-torogao-cli.md"
    },
    {
      "digest": "sha256:14dc3aceeaed671704ef2570c19232fd742eb228c17b4abdc4e863ebba3bc4b5",
      "size": 2294,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-torogao-editor.md"
    },
    {
      "digest": "sha256:89ffa8114acc30aa0e07f6af5022b8cbbe85008e60d50412e4fea222500a0808",
      "size": 3653,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-torori-catalogue.md"
    },
    {
      "digest": "sha256:c1694db60862805ce984dd5934815db755b6cfa2851981a59fc0762febcc4a0e",
      "size": 1980,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-tweened-panel-motion.md"
    },
    {
      "digest": "sha256:9d14d5ffc1078e3bb3d162537e80158deb420c3e819275441820dcb17838a077",
      "size": 2167,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-tweened-puppet-loops.md"
    },
    {
      "digest": "sha256:7c991c2add9dce3e63beeb416ea560db009281fdc9fd7b492226eeb1c9c9756c",
      "size": 2414,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-voice-pipeline.md"
    },
    {
      "digest": "sha256:39027341f6defe04aecfcf9c1684112789ce4741d1f086284dabf98025ae646c",
      "size": 2072,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-voiced-long-form-scenes.md"
    },
    {
      "digest": "sha256:2400fc332dc172537e77841695f9495139dd9aaed2979a41a6cf40e6ead1c6ba",
      "size": 1999,
      "uri": "skill://local-skill-search/catalog/nsfw/heads/local-wan-native-parity.md"
    },
    {
      "digest": "sha256:0b3f5f7b0200101e7e599029a4fa775cbe2f203a4d353651dc72639c5b854753",
      "size": 1430,
      "uri": "skill://local-skill-search/catalog/nsfw/media-production.md"
    },
    {
      "digest": "sha256:d7bf63d0f6dd5d7e3b1713c5bfb12bf8b666e2591bc7be126f4113ab2968166f",
      "size": 1053,
      "uri": "skill://local-skill-search/catalog/nsfw/publishing-release.md"
    },
    {
      "digest": "sha256:fb3d149566b4b85fc676f773e1cc53638082b8393e7390c86be15b7d9cdd9dee",
      "size": 849,
      "uri": "skill://local-skill-search/catalog/nsfw/research-writing.md"
    },
    {
      "digest": "sha256:4d4ea79c20773a77ed357afc8a13cca1c65b77bd67f5395e1cb570773c1f42ed",
      "size": 5194,
      "uri": "skill://local-skill-search/catalog/sfw/_index.md"
    },
    {
      "digest": "sha256:8ca91f897821d917d644d9da07017ddffa0d08ad5a7343963a27fc614f4f83ee",
      "size": 456586,
      "uri": "skill://local-skill-search/catalog/sfw/catalog.json"
    },
    {
      "digest": "sha256:a01cb986d1891d4e6a5bef8ca097a3fcc7166f82e9a8322979a9012ff548e78d",
      "size": 9102,
      "uri": "skill://local-skill-search/catalog/sfw/character-animation-1.md"
    },
    {
      "digest": "sha256:8bb95dd440c6a39ed21380692a8b8ebcc04c9ca97aa4a53dadcf69f1a2942fb1",
      "size": 8758,
      "uri": "skill://local-skill-search/catalog/sfw/character-animation-2.md"
    },
    {
      "digest": "sha256:0c93ac366004647eb133b8db9460afa31e4119f5080543492280f2e2767461be",
      "size": 9083,
      "uri": "skill://local-skill-search/catalog/sfw/code-craft-1.md"
    },
    {
      "digest": "sha256:c5cb5339c38b9745b645740c8266c24235cb9c9b8d92c5bd0c3b3f1300400693",
      "size": 9024,
      "uri": "skill://local-skill-search/catalog/sfw/code-craft-2.md"
    },
    {
      "digest": "sha256:ed23b6562dbe81d3f4d7e9122d7a86afa8fff533bf7febf61d61b528ddd75e00",
      "size": 7927,
      "uri": "skill://local-skill-search/catalog/sfw/extraction-corpus.md"
    },
    {
      "digest": "sha256:a794ab12c5a6c7d8b27a7f9365c12e45fb59268c050ba1bc8e18f6139cc48d19",
      "size": 9229,
      "uri": "skill://local-skill-search/catalog/sfw/fleet-members-1.md"
    },
    {
      "digest": "sha256:c1f149127210733be2bfaea9dfc3105ee78106c3b816fa17951695d07cb83964",
      "size": 4443,
      "uri": "skill://local-skill-search/catalog/sfw/fleet-members-2.md"
    },
    {
      "digest": "sha256:18f7ce29a2c663934bdd7f615405c235f1d4e7ab3b930d8732d2b76c3000567d",
      "size": 8414,
      "uri": "skill://local-skill-search/catalog/sfw/game-building.md"
    },
    {
      "digest": "sha256:649803166d68de9a35ba361f9bffb802541074149229aa33074edecac512c7bf",
      "size": 833,
      "uri": "skill://local-skill-search/catalog/sfw/heads/api-and-interface-design.md"
    },
    {
      "digest": "sha256:029d0980b1ee8b16503f8743e8f46db111fcebebdf77df6160f25e6a359137d7",
      "size": 2747,
      "uri": "skill://local-skill-search/catalog/sfw/heads/firebase-ai-logic-basics.md"
    },
    {
      "digest": "sha256:86a73bb993ea1c5da943deea2ce70329ec613c43e6636c5902651cf60cff355f",
      "size": 7823,
      "uri": "skill://local-skill-search/catalog/sfw/heads/firebase-basics.md"
    },
    {
      "digest": "sha256:0aa18ad5561ea3e8475c0a5d22e1b9d4f4f83f7582004da50cf02c2679c262f7",
      "size": 6200,
      "uri": "skill://local-skill-search/catalog/sfw/heads/firebase-firestore.md"
    },
    {
      "digest": "sha256:528c8d30fc02a3893b23bc90d22ba643e713833d490d268605f98c62296684d8",
      "size": 4943,
      "uri": "skill://local-skill-search/catalog/sfw/heads/firebase-security-rules-auditor.md"
    },
    {
      "digest": "sha256:165312adaefaf3582d5897ab776c4450299fc31072d9c112a3946615c10b2c94",
      "size": 6885,
      "uri": "skill://local-skill-search/catalog/sfw/heads/firestore-rules-creation.md"
    },
    {
      "digest": "sha256:318242a70bde743bee00c13433e6c7c41fe71e227f53994e7ae9ef4b7f7f1118",
      "size": 438,
      "uri": "skill://local-skill-search/catalog/sfw/heads/github-personal.md"
    },
    {
      "digest": "sha256:1157483dbb1b355a7333b2e411451ca3005004a3d45121f8618eff2117575bea",
      "size": 1492,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-acp-diver.md"
    },
    {
      "digest": "sha256:74fd9a92109b5023af7cda591647ecc0673c7a3520d5f0b73b9f2a5202a8403a",
      "size": 6716,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-agent-cards.md"
    },
    {
      "digest": "sha256:91bc256b27798b27a28368d74da8127e1b426722fbf0266bdfeab4a78e54b268",
      "size": 3316,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-agent-file-intake.md"
    },
    {
      "digest": "sha256:ca8791651df442f7365a2a98617bba3ff0cc6310d3d7657c08ceeaa5e2e94aed",
      "size": 2334,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-agent-guardrails.md"
    },
    {
      "digest": "sha256:ce79c6a891eb80d92c79369127fde8b49b4af72282d7eccd6dbc4070624daa02",
      "size": 2871,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-agentscript-dev.md"
    },
    {
      "digest": "sha256:f21165784d3b700f17f199022b2338f10e8ac3689177de6de54cb74bec9cad4d",
      "size": 2343,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-ambient-life.md"
    },
    {
      "digest": "sha256:d4cf0a90128390c63063c1d42fb5cf8ad848fc0396dcc437566f1c299e679060",
      "size": 5875,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-animate-a-character.md"
    },
    {
      "digest": "sha256:a169d9a7527a63362b7479f625a5e2cf6d7e50aece63ed5f404c00ccc5050050",
      "size": 2819,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-animation-grammar-atlas.md"
    },
    {
      "digest": "sha256:1069d97e029480fd23db2d24089aceef278a1c82148ce303fd41fd07ec9fe268",
      "size": 2564,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-art-direction-loop.md"
    },
    {
      "digest": "sha256:457830b9ea9a4d60528d3a209c5492f7f907890179183e7515cb74d82879dc84",
      "size": 1943,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-assetripper-rung.md"
    },
    {
      "digest": "sha256:5f075fd34bbc433a3aeb158f2f654705dca2b18abfad14cf8619e5586ead4e3b",
      "size": 2238,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-bacchetta.md"
    },
    {
      "digest": "sha256:b5f81037204f93bc4f7e132cd38583b331722f3b3b8543de065956689ac87b45",
      "size": 2449,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-blender-rigify.md"
    },
    {
      "digest": "sha256:a75ca7262d3ff30840bae594f84b987402f15160ffccdaa046e5f3c204e88150",
      "size": 1905,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-bloch.md"
    },
    {
      "digest": "sha256:44350dc51e3d77ed68effbe1124c994ed1710334ed68ed387ff02225f11df8e8",
      "size": 1802,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-brainstorming.md"
    },
    {
      "digest": "sha256:3e49e2429090e1bc157141f879e8210ac1c015df268ec5d7e0b939a33647a6b8",
      "size": 1957,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-bundle-native-reader.md"
    },
    {
      "digest": "sha256:f4dd6a2a8f5a5d772a949d341b0b59156253456b9cf2f3a870151f724bf21e6a",
      "size": 2185,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-bunker.md"
    },
    {
      "digest": "sha256:46e8de33d4d9cc75125754421f9a93b92718436d0d1a6b26ac2a9895ceb03cd7",
      "size": 3192,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-character-art-production.md"
    },
    {
      "digest": "sha256:9ca33b0ae91d23c3d1a4d551c9c5e657708a32d6dcff1042cd8798d6d7eb713e",
      "size": 5059,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-chunked-transcription.md"
    },
    {
      "digest": "sha256:5c42f6cec3865608f2245de83ea69527f14d2a14cfae4a3bd1d7ff072249a086",
      "size": 2720,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-companion-idle-animation.md"
    },
    {
      "digest": "sha256:0965b85508fa662c0e66cc5766bf0cb3f408ddb0130d9c462e7dd2df9f88501f",
      "size": 2345,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-crates-publish.md"
    },
    {
      "digest": "sha256:41fd8145d979767bc6bbba227776fb1157cfeb29e1506384a0d15bec980fae96",
      "size": 2550,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-create-formal-verification-skill.md"
    },
    {
      "digest": "sha256:fb5d5cec84033b9740d82b7419056be315e470195a591053b768234181d1e5b1",
      "size": 5340,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-cubism-inochi2d-authoring.md"
    },
    {
      "digest": "sha256:008f4ba643119ba435432513ce2c75217748dc8f5815dd40a5d65c56cb0af048",
      "size": 2173,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-desperado.md"
    },
    {
      "digest": "sha256:d20263ff8dd1c11fe18bbaa75d8aae50e131c12de237d4ace322f2ad09c99dc5",
      "size": 2056,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-diagnosing-sessions.md"
    },
    {
      "digest": "sha256:cebaf2799f642e83eb04f6c93a3c13fa9041b33e981aaf45e44a6c8f78fbf15a",
      "size": 2971,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-dimensional-attribution.md"
    },
    {
      "digest": "sha256:70a844a9737349bfd1630ffee6b3caa4de2a4529dd935a7ec437dc6b7bc83497",
      "size": 640,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-diver-docs.md"
    },
    {
      "digest": "sha256:0683b57069d7ca5f5ed0ad73837b5e988b65b35423a14fe61d2e6653cfb56c24",
      "size": 773,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-diver-lsp-config.md"
    },
    {
      "digest": "sha256:7d55a51d333b566eb85f3a254f3542e91d0f17e15c87585990ab9782cfe3372e",
      "size": 1712,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-domain-checker.md"
    },
    {
      "digest": "sha256:45f1d0b830d7d0f764fe878d989223bad5f7d7e601e1546bd0075b8222f89e0b",
      "size": 2162,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-doujin-corpus.md"
    },
    {
      "digest": "sha256:3bbace55fc10276239c8a6afe91c9847de3edacc9f6be873039c4548244b43ef",
      "size": 2211,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-dream-transitions.md"
    },
    {
      "digest": "sha256:f9a8aa225f82ab06860a401fb836bc0030ab189a1f16a0d61f6773a575d7aa1a",
      "size": 2320,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-eigenstyle.md"
    },
    {
      "digest": "sha256:8756b73e7827776438326a07ca8ddd8b91ba5e6d28424366eeaf229b896572ab",
      "size": 2743,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-environments.md"
    },
    {
      "digest": "sha256:0405630ec51736d80d2f888cd0cd063bb856cd89e417720b14ce0d6a52a12186",
      "size": 1467,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-f3d-verdict-render.md"
    },
    {
      "digest": "sha256:c90e94f334e9d6b43b5efdb287ab79994c71e1a2a685d1827e52da898652e1a5",
      "size": 2960,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-face-plausibility-gate.md"
    },
    {
      "digest": "sha256:404c1d2d51dba205637f840d0eb923fee008213bea145cbc0c40ad37b165c37b",
      "size": 2933,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-face-state-measurement.md"
    },
    {
      "digest": "sha256:57c38ac7bf19eefb8cf1fd48e2a61a919063169564d4a6149f928fd4054364c5",
      "size": 2815,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-fathom-dyn-census.md"
    },
    {
      "digest": "sha256:453e29ddbc3dabc07e7629879c37e3dc896269ad6928a4e0e01c981525c7a3e9",
      "size": 2743,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-fathom-game-extract.md"
    },
    {
      "digest": "sha256:b469c50df78200c3c366d9802fc612370aab466986c41e7f11885e1e05aa06f1",
      "size": 1827,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-fathom.md"
    },
    {
      "digest": "sha256:2678a2bb572137659168903256d234372fe2abd09942cb9a063bd8630711fdcd",
      "size": 1346,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-fdroid-publish.md"
    },
    {
      "digest": "sha256:26b6e6891df03a6f672c1ea7bdba96b6d4f8e2887aeb2c6160aa00b95a1c612b",
      "size": 970,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-flow-agent.md"
    },
    {
      "digest": "sha256:0a65be1f805b038581aa6ced9703c0f4955a197a57e28ea34c592cf0aa01fbd2",
      "size": 2329,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-game-feel-juice.md"
    },
    {
      "digest": "sha256:5ccfdc9ec164266be2a6ec27778b4c89cba74ea76b2458a55d7cc4ae51b1cc96",
      "size": 5289,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-game-intake.md"
    },
    {
      "digest": "sha256:c637fe8814d46cb404ee17b48f603251601573a161ae1da40fa7c59e7dd84276",
      "size": 2133,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-game-lessons-harvest.md"
    },
    {
      "digest": "sha256:c6bc1fe27f4d9eb25c01b5979e110243e01591e6cdaa38b7e9baf24cc1173e2c",
      "size": 1427,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-gguf-radar.md"
    },
    {
      "digest": "sha256:808677f4860242d3a6487e96ab496d7cbd6f5cc540e18256baac86c1df009e35",
      "size": 2262,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-git-wip-guard.md"
    },
    {
      "digest": "sha256:280a3022f035db2fac809de1de011a8cb07aa979aebe98f8f3094a433ba7462b",
      "size": 1534,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-groom-cloth-first.md"
    },
    {
      "digest": "sha256:32662c77723e212290d3d088102513a163473fd891db53d3e83553b77ee02e45",
      "size": 3009,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-headhack-modelled-heads.md"
    },
    {
      "digest": "sha256:88cf881bd57d7a8de91a419d53c1275526668e5ac4aeaab14c43bd3078727296",
      "size": 3576,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-hotel-tales-grammar.md"
    },
    {
      "digest": "sha256:0f5b02b6385aa9cbc043fa7a1385ba74436176e586b61ac446106e3bed9665e1",
      "size": 1195,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-hyperfine-bench.md"
    },
    {
      "digest": "sha256:1a641059cc15a875b6052b730825af55562c715a98b7c63afc33853882eaea04",
      "size": 3370,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-hypno-technique.md"
    },
    {
      "digest": "sha256:f85405d3f9a362bcceb9b864bc1de51809746eafa08584c51e22f6601a8bf976",
      "size": 2023,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-il2cpp-native-rung.md"
    },
    {
      "digest": "sha256:0e2ea65ab8ae0a77f8079c6ad663ebba7a001ecfb087cfc4574df318f6fb495f",
      "size": 4846,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-img-video-mesh-pipeline.md"
    },
    {
      "digest": "sha256:1f5cde84e897a5821260172adbf849168c3e735771ae59dcbef1b9ce0d1a2676",
      "size": 1608,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-img2video-pipeline.md"
    },
    {
      "digest": "sha256:6a924d34a6d39b0c42cb9e805f95a38f7f592f6d11482408bcf5ef5cc1eee57d",
      "size": 3915,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-improve-ui-motion.md"
    },
    {
      "digest": "sha256:3180b14038c648dd8168323fa6d150b963dba7a90048e7a38d416a255d827df9",
      "size": 2143,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-iostore-rung.md"
    },
    {
      "digest": "sha256:c799cf14c7f73933454105bbf497413f674d64b46c617f2663dfe37a371cab1a",
      "size": 3063,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-job-guards.md"
    },
    {
      "digest": "sha256:1ea0f066e3a3e196d17c7d26e556151999f8eb6bccc2e22215be55dd9ddd0d4f",
      "size": 1814,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-kenney-sourcing.md"
    },
    {
      "digest": "sha256:17ba93ca186a6f8e5cd91e9781a0d71565927ae47fe0207f61151f459df5b366",
      "size": 2846,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-kinetic-ui.md"
    },
    {
      "digest": "sha256:a7cad674c985407ed14bcaf78ecc6048e586729e8f791312fe743cba354bbc63",
      "size": 7041,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-level-construction.md"
    },
    {
      "digest": "sha256:2d9a8449870395c730101dafda711cd1060b4a001bb919474dc19b6488ced25e",
      "size": 1117,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-light-show-publish.md"
    },
    {
      "digest": "sha256:d96a129676312ab6fb931ed465eeb1e8adc186f355eaaae5f979e81ddd0ac1e4",
      "size": 2222,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-live-measurement-gate.md"
    },
    {
      "digest": "sha256:4c6396267fad52d4105f21439359efdafa1e8e3390411359a190bf1841aafc92",
      "size": 3860,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-lovense-api.md"
    },
    {
      "digest": "sha256:6940eedcfb85566d3ed8bf97aee2ce78f28c6e73fc60d9fd359585bfff419c31",
      "size": 1704,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-lumen-sfw-pipes.md"
    },
    {
      "digest": "sha256:b846e99327356cee5d232f1ab06a3da439eda784e3e50a273f7fe8c4a5f8149e",
      "size": 4543,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-lumen-sprite-to-3d.md"
    },
    {
      "digest": "sha256:c64aa65a935a2e1e23fbec2c4be53368301bd1f08a296b54a1834eb7424f9564",
      "size": 1693,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-lumen.md"
    },
    {
      "digest": "sha256:dfe406c29bfbdae838ae23d3c0a0c1c6ac50cc5be2f95e08d5501a47511fe3b0",
      "size": 2109,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-lupin-phaedrus.md"
    },
    {
      "digest": "sha256:ad2dca84f4dc197947aa7e77865cf96c347d472fb08cc066545fe5f56d1bf37d",
      "size": 5394,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-manga-pages.md"
    },
    {
      "digest": "sha256:d424e8f457a95a77b5ca6eee2989374a043504099c5f7b5c1fbc8e8ba71aede8",
      "size": 1843,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-mate-ladder.md"
    },
    {
      "digest": "sha256:84c9461d39e566532b60ec7fdb11f09868ac5e6e7eea0a9f1b4142f9a8d5fc0b",
      "size": 4556,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-mature-avatar-pipeline.md"
    },
    {
      "digest": "sha256:0bcc6025ca97b804bc690f2ac4c6cde5cb1f9399ff5c7d6984a4c5f84d203640",
      "size": 1332,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-mcp-contract-testing.md"
    },
    {
      "digest": "sha256:97628f64c092a2df0bce49f1ea1a3465a831bee9476c0026e99fc05a3b710ac0",
      "size": 1771,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-md-table-format.md"
    },
    {
      "digest": "sha256:7402675050402e92415f93fe3f8ae5dece3c5ca2d3cb79a44a9f73693e4f7821",
      "size": 2382,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-media-qa-gate.md"
    },
    {
      "digest": "sha256:dd478283b8b2df8a14ab597f3b7094cb3a8d5b541991103abd89401604944676",
      "size": 1965,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-meister.md"
    },
    {
      "digest": "sha256:d15bc5de5c5b2fa6be25e800b068f3fd0a394e7f8c6173578fa65a9cdf607aaf",
      "size": 1371,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-memory-curation.md"
    },
    {
      "digest": "sha256:e02c360af7b199415d37e08e6595201e1597320836c3e71de0aa9bfea7874f7a",
      "size": 3086,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-mesh-trial-repair-qa.md"
    },
    {
      "digest": "sha256:2ba61d4a822a834ca1199c4bc2edbe84e5fa27e4b9c99b7151ed15e9841978f1",
      "size": 3084,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-midi-generation.md"
    },
    {
      "digest": "sha256:1b0aa4025c132157946060c3cd34826a78313e39fc28fa9fb3dbb534e71c160a",
      "size": 2612,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-model-gate.md"
    },
    {
      "digest": "sha256:9c1860ea0ccb1f50484975dd65f36f81cbbb9235776746fc126fbe007db5066d",
      "size": 2303,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-model-route-ladder.md"
    },
    {
      "digest": "sha256:2cd3a25b0ea1f335e3f538199c5fbaf356103fab137e9a02e6ebbefd25f76bc9",
      "size": 974,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-moonwalk-debug.md"
    },
    {
      "digest": "sha256:c9b02dc1908db63143432fb6dec647a072c9fa12ab511b78c140a440b7dc428a",
      "size": 3888,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-muse-linkedin-learning.md"
    },
    {
      "digest": "sha256:cc455836723811f4d7a97f981cbaaff043e47002cea04a876a885de7f69dfd2c",
      "size": 1862,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-mvmz-decrypt-rung.md"
    },
    {
      "digest": "sha256:6e6cb0037f9a8ab2e11168548d7a97fe1c915586f527665c78361b691e5e851e",
      "size": 2392,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-nanolize-run.md"
    },
    {
      "digest": "sha256:6bb4a2be58f82b2b4e783395c1f827ae104213445f4185a641804e4fa1133045",
      "size": 3957,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-nsfw-face-states.md"
    },
    {
      "digest": "sha256:55014925deb118011440e3ebb69c339fe87bbe10f8b4100205eb9867760bcd5b",
      "size": 892,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-ontrack-publish.md"
    },
    {
      "digest": "sha256:76c63cd448fe568e05c097d44bc1a7800d17831fb3d802f4b96ec78710f289e5",
      "size": 2706,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-opennsfw-library.md"
    },
    {
      "digest": "sha256:d644d7b2ec94f0fd90bc81edfc03dab0ead02288f27119e5322987bf38901d74",
      "size": 2431,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-opentoonz-host.md"
    },
    {
      "digest": "sha256:673b16cfa9b751faada134796323d55e50105e5febd8ef1a9b4c2deca2d24c47",
      "size": 1806,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-openverse-sourcing.md"
    },
    {
      "digest": "sha256:2a4a1ff0bf95e0370150c241cfc106e790407e1e00bd1b75598c79e8d82d3d2b",
      "size": 1307,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-owner-voice.md"
    },
    {
      "digest": "sha256:a45b53069de19b7cc4f78ca84fb6b78d7656e7d936d5d90f076555ece4a71f3a",
      "size": 2405,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-p3-production.md"
    },
    {
      "digest": "sha256:1a55db36e3f6ba0d632ed99b108f63621ae5ec2ea4d5908ca10c9eb2d714b2b3",
      "size": 1610,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-periscope.md"
    },
    {
      "digest": "sha256:fb0bd79aecbe419662fe40cf73775316f522719f380d2fd4d88423e04fa829a4",
      "size": 3596,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-phlow-patterns.md"
    },
    {
      "digest": "sha256:53d427792544e37d779dd3e0f7bc7b29bc1c81e951ab30cf7d08f4e367b61562",
      "size": 1850,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-polyhaven-sourcing.md"
    },
    {
      "digest": "sha256:91b14ee85a995307b5de0f42e20a3d30238a4b6f29bc0cecf8286e028538fe5c",
      "size": 1412,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-pratique.md"
    },
    {
      "digest": "sha256:13b40112ca5351c9988afbd2eff0ca7f7c83723a2266b4325b6bd63c1ff04936",
      "size": 4134,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-primo-dispatch.md"
    },
    {
      "digest": "sha256:0ed0788b83cef812a6d9e2643bba5089f93a25d99013b6002db19c85f4ab98bb",
      "size": 2238,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-public-apis-leads.md"
    },
    {
      "digest": "sha256:e42edf96258c758e26f0a513df01f12c47930871d318e53317a7fe1bd9eb2fc0",
      "size": 1209,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-readme-media-refresh.md"
    },
    {
      "digest": "sha256:cf83dbf879bb0f7480195889f7eee686f4e078c550eb072b8824d78c8c443ad2",
      "size": 2300,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-readonly-db-role.md"
    },
    {
      "digest": "sha256:1db18520e79b6ddf381e8e3a61dbefefeec229a1f72462c5ca19d485855edbcf",
      "size": 1483,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-receiving-code-review.md"
    },
    {
      "digest": "sha256:f54aa19d561c2ae0b8a1d5d0508a2587a91a56f590a5232c2167642c27ef851b",
      "size": 4104,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-remake-a-game.md"
    },
    {
      "digest": "sha256:fab7e908dbede816eedb16981dd448c6166925479e34ca3a7f4f533dbdbd8610",
      "size": 1962,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-repo-standard.md"
    },
    {
      "digest": "sha256:44f837d63c463916511f45b479aa57b6f6f99537bb4cf9d629eb4f57ec492a01",
      "size": 3195,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-review-ui-motion.md"
    },
    {
      "digest": "sha256:1e3cb5e6332b4890495f22a35d7c3cb2cb2589283997281ead927d4d2acf897f",
      "size": 827,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-rose-nvim.md"
    },
    {
      "digest": "sha256:be266939c5f2168ca223db237d2fa1abc62fc1feb018f936b6f938504124cdfa",
      "size": 1468,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-rose.md"
    },
    {
      "digest": "sha256:47d2f2ae2dca8777a1ae06f22c3eae826a1fd578c5bbb9e5cc3baa0372f14053",
      "size": 2213,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-rotoscope-route.md"
    },
    {
      "digest": "sha256:d038376259777b75d4847a4c81e4ccfa423253158f80ba194da8c5ed30de1df6",
      "size": 2498,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-router-fingerprint.md"
    },
    {
      "digest": "sha256:583e2d7a5170f16d10ea3f388c3893c7ec8589fc314330e9e37b6439998f3414",
      "size": 1342,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-sam3rs.md"
    },
    {
      "digest": "sha256:4ef0aa51b5c11a2ea07ad53156c61c6f0ad0b4907c469412d8b80c72effe32dd",
      "size": 2834,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-scan-wrap.md"
    },
    {
      "digest": "sha256:b61f2bf5372937c80b9593311679d29851bf0db47e2b9d11969facb13a463a7b",
      "size": 3008,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-sculpt-first.md"
    },
    {
      "digest": "sha256:39845cffd6711f8b99923937b1b7070cdf5d6caa33a927551e56eb2d3ccb44e6",
      "size": 1666,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-seahawk.md"
    },
    {
      "digest": "sha256:3cbb450e8c16e0f870d4f14d1717fa5407f4c6502a3e8cae473ed3b712f9fa16",
      "size": 1847,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-semantic-search.md"
    },
    {
      "digest": "sha256:2c07e1be211c17a771e6e6757abe3de85bd4358d8f15814809b8556d0c564ae1",
      "size": 2574,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-sf-code-analyzer.md"
    },
    {
      "digest": "sha256:9db61be6f0123d5d6aaf9460829cd6d533734105fcca5de4905e7b61db8607af",
      "size": 1329,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-sf-mcp.md"
    },
    {
      "digest": "sha256:91988056a4c7484a499763cb528bc17dd3e797848384e0b32d2bd23914fb22d8",
      "size": 1990,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-sf-org-workflows.md"
    },
    {
      "digest": "sha256:75428193d54f63bd32985c4bb073c09edf5d3ea910b39e9177d57b6e489dc97d",
      "size": 1929,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-signal-from-expert.md"
    },
    {
      "digest": "sha256:81b9a00ffede9d06527f970a2a510667082b95bab51c837375c6bf43cfc5075e",
      "size": 2273,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-signet.md"
    },
    {
      "digest": "sha256:1211b2d36a193584077a5675248e3cc42e65528c592f8845740bcdbc22472da4",
      "size": 4120,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-skill-trust.md"
    },
    {
      "digest": "sha256:4fec92f96057e874ec08481fb47ecd797fa5bfcbb260926c530316df340c0516",
      "size": 2276,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-slipway.md"
    },
    {
      "digest": "sha256:ebe9f195deab2c4f836aee37a5e52e1e1173129c7825671e8a94bff01570a63b",
      "size": 1773,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-smutbase-census.md"
    },
    {
      "digest": "sha256:589b0230bd782ddca5aef853744a18aa785cf4823f319b2758dc77097fa394c2",
      "size": 3438,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-source-mdl-rung.md"
    },
    {
      "digest": "sha256:85b68e739515920f5a8633f6d359b0df84255b96b6b6ef36bf42a1c9c31addde",
      "size": 1450,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-spina.md"
    },
    {
      "digest": "sha256:04a6147417081ffbcf73248b0200c0dd31c67c430478d76105087913001599d7",
      "size": 2517,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-spring-gesture-physics.md"
    },
    {
      "digest": "sha256:b9a3bc5c53ff5d0ff2943140386a3267a7b52a77962a474d4bd69a2caebc0608",
      "size": 2868,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-sprite-acting.md"
    },
    {
      "digest": "sha256:070181cbc21a8d5e9768ca1e6a132b01be011c566cef83e21a26f761b3d2708b",
      "size": 2340,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-strict-clippy-burndown.md"
    },
    {
      "digest": "sha256:3b77e928433c6a763bf3e3d07beb741fbd60012e74d38d83758b5c6d9662d66e",
      "size": 2371,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-strobe-asset-intake.md"
    },
    {
      "digest": "sha256:be658ccc1fbe2d1b5906146c6ff0112ca192bdfc880cb1358036c3fd9d7db9ec",
      "size": 1261,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-studio-brainstorm.md"
    },
    {
      "digest": "sha256:517bca253054cdde977ec5fafeb0fb4ffae8c53e61a81a2615bab506f856d0b6",
      "size": 1192,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-studio-create-epics.md"
    },
    {
      "digest": "sha256:d09856a844e36967008ea30d9769b726d859c680c256c1203f5eadbb3cecffa4",
      "size": 1060,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-studio-create-stories.md"
    },
    {
      "digest": "sha256:62ffbc0240ea1a8ddf5561f399926b74fa7a0acd325a1db23b44f8d179a7d35c",
      "size": 1118,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-studio-design-system.md"
    },
    {
      "digest": "sha256:b30415fd665f4a1aa28be8ab066bfba7b7ff2aa426e52149782bf058746af820",
      "size": 1100,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-studio-dev-story.md"
    },
    {
      "digest": "sha256:81eea0ac7796f070b47e71f8122cebed826e2bd74fa0c7997f67a1f424ffaa36",
      "size": 1194,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-studio-gate-check.md"
    },
    {
      "digest": "sha256:afcfeec48c9d8ae945764c0734fd796f5d7adc823678771ebba090363b25e719",
      "size": 1377,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-studio-playtest-report.md"
    },
    {
      "digest": "sha256:ef5b7c2a6d99d3912596371a697c40ef31c9ce9fbab816a210463893e87dddc4",
      "size": 1221,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-studio-start.md"
    },
    {
      "digest": "sha256:0512a65fef3fee1dadd2407dec5fe97557310c32d5a9fcdb06696e8d6dcc6bd5",
      "size": 1178,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-studio-story-done.md"
    },
    {
      "digest": "sha256:303456409113feea17bdb1d268fc530e49c28bf910123fbf5e30075637e748ae",
      "size": 2054,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tackle.md"
    },
    {
      "digest": "sha256:1f6e831e911b7a27a2fad831993e1448f57c5655325a02b77c2c25cf439f7570",
      "size": 1901,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-teach.md"
    },
    {
      "digest": "sha256:20b5b9608c644b99134c3e49ad4222272a18090972bbfe568642666458e7ea06",
      "size": 2102,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-theodolite.md"
    },
    {
      "digest": "sha256:e6f2fb73545e74ca8403b1fb3984c72bf49f95138d20e3499490b0e6730719ca",
      "size": 2477,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-apex.md"
    },
    {
      "digest": "sha256:901c1eeab41e2da39ecda6f170186d34b5cc6973a0af530746f5df3a20708823",
      "size": 3389,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-aseprite.md"
    },
    {
      "digest": "sha256:db5f4d47de03a050efb04921bc82ef1e71bed57d015f11581e6011f2cd0be53e",
      "size": 2221,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-astro.md"
    },
    {
      "digest": "sha256:5a5f4ffe103b138e80eb0fa0543bca3cacd5b2393bc3ebd959cc051a8061bb70",
      "size": 1979,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-awk.md"
    },
    {
      "digest": "sha256:c9b11404672ffe0be4b705944533eab2c9ec68a53e572031a481bfd516fc9db5",
      "size": 2018,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-bash.md"
    },
    {
      "digest": "sha256:31ba2f54cc4748fbff71ddb0d12c7dfb875cee702fb399dff778ce95aef5dee4",
      "size": 5314,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-blender.md"
    },
    {
      "digest": "sha256:9acf0a8c675b16176943d0605b42e97990ddb98a954b37bc0b59aa974f46536b",
      "size": 1963,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-c.md"
    },
    {
      "digest": "sha256:ba91fe5278797a09965910a5e917ec57c0659965c79bbf0bd04eebcabaf01d2a",
      "size": 2170,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-cmake.md"
    },
    {
      "digest": "sha256:9bb47b809e107d5d16ea33c6226b58fb3c8cbdd763eb3bab54c7eeb9d16fe86f",
      "size": 2150,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-cpp.md"
    },
    {
      "digest": "sha256:e65a5d5f8dd5e6636af2f8e72ab18149af53848f0eee36e9e22581aafe742d0a",
      "size": 2133,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-csharp.md"
    },
    {
      "digest": "sha256:cc70ee343544f84565a675d983eb6fd20a714c141fd7ed6ffc543173f4cb661c",
      "size": 2481,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-css.md"
    },
    {
      "digest": "sha256:7ae27e0c932a37b0fae3cf3291204b97cb7227a801743730a52ed3549adc355f",
      "size": 2539,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-cuda.md"
    },
    {
      "digest": "sha256:b18f4cf3a0b902b23e1e6f7e84c4bb3190b9c9ddaf13f4227267cac335c60ae8",
      "size": 1586,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-d.md"
    },
    {
      "digest": "sha256:86a71be80f27495cfd11482ca7989428ebf1b277141fbadaf71a2ec3289d507b",
      "size": 2390,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-dockerfile.md"
    },
    {
      "digest": "sha256:136e96a195bdc9136b82b3ab228b8eb654c38ce68b9b9dd2fade3117f84186e5",
      "size": 2052,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-elixir.md"
    },
    {
      "digest": "sha256:dd8cd1c982fd410c77301214cd8930cb4eda26eb4a89502ad713711741a083a3",
      "size": 3533,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-ffmpeg.md"
    },
    {
      "digest": "sha256:98cc5baa703624fee10c1fc94fb1bf0d0ddb906c15265f8b5efb3924334437d2",
      "size": 2019,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-fish.md"
    },
    {
      "digest": "sha256:871479634d3361eacdc970b0a1eac27f14f2858f06ae1dd9fff90f20d52f990c",
      "size": 2390,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-gdscript.md"
    },
    {
      "digest": "sha256:027060edabc4f060a8e589a28cb675663427280865ed40fbc4e3228381afb743",
      "size": 2432,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-glsl.md"
    },
    {
      "digest": "sha256:2b7af437f582331a44509a4b7d02e7fc6b6e28e96bb8dafb58e148a4e3539999",
      "size": 1753,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-go.md"
    },
    {
      "digest": "sha256:a07755289f18eb0524e8a8b18b18a00424de2d6732c337ff0de59c0ad5234ea6",
      "size": 3290,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-godot.md"
    },
    {
      "digest": "sha256:23a3e9ea3e4af9d2c8e0f7471dda7798b360f8e94c3562df892d0671f987b44b",
      "size": 2505,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-graphql.md"
    },
    {
      "digest": "sha256:56b2a10263102bbcdeac145aa162a723995530fd242926d72274ebc4f0177c18",
      "size": 2287,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-groovy.md"
    },
    {
      "digest": "sha256:4e7b926b96fa84f1eae57b6bdd0a77fdd66c6e8284cce8eb224be7b2697e669b",
      "size": 2482,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-hcl.md"
    },
    {
      "digest": "sha256:b663722855de730d3d3d9f646e3d266b05efb66de601d49fe7ef53dc969edb05",
      "size": 3596,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-hlsl.md"
    },
    {
      "digest": "sha256:e0562bb3b4b9a9edda6decaa6fa38f9bcca4aeeffe12fc5851302daeb1357fe5",
      "size": 2596,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-html.md"
    },
    {
      "digest": "sha256:53b8c1393d19de108d4b0a5568f7abc37c5691d09d70cc164ff0016460c0237e",
      "size": 2122,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-java.md"
    },
    {
      "digest": "sha256:b400af416384b933dc03bc564174c1a128aabfef1150dae94f0ca624a5a306df",
      "size": 2420,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-json.md"
    },
    {
      "digest": "sha256:2830f24a388a745f8ca8c1569c5cedf9cd7e0012aa50fc2519f141792279920b",
      "size": 2341,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-julia.md"
    },
    {
      "digest": "sha256:7182440991a329527b6dd7e90944afe025417c85e46846b849f7b9f255f0c50b",
      "size": 2170,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-just.md"
    },
    {
      "digest": "sha256:2e56532c2f3b2eb93bb5c75c103e4da8bff4dd34c3afe81ae9284d96fed58eb2",
      "size": 1291,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-kotlin.md"
    },
    {
      "digest": "sha256:79444d8ffa35dcd8851ccf8432709d685c5a1091edb01229720a63c14435d456",
      "size": 1022,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-lua.md"
    },
    {
      "digest": "sha256:2375a1352539cb3ccdb6bb01a6564169d8d3167e260ae96866e018b0610c06c5",
      "size": 3453,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-mcp.md"
    },
    {
      "digest": "sha256:40d9379b6b042a0c3038704bbf23dc3010a7cc2ec60b2ffdc00424cbae48043a",
      "size": 2485,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-mdx.md"
    },
    {
      "digest": "sha256:6c6c6714279d112fc09b2803dd63fe67a078496de7529518cf0b82a1669664eb",
      "size": 979,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-mojo.md"
    },
    {
      "digest": "sha256:7a165043652c9d684f8215a31cf59e86d359eddb77ec5be7ffb6d4526c92a4df",
      "size": 2435,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-nginx.md"
    },
    {
      "digest": "sha256:62da2266a9c7765749c94e7c6040d769cf481897be77e90e72b7b7cdbca3a3b0",
      "size": 1964,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-nix.md"
    },
    {
      "digest": "sha256:7518ce1c9f4ce18b1c0fe4cf00543695a38fb3d02b18ccf5087fbfee684ed1f0",
      "size": 970,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-odin.md"
    },
    {
      "digest": "sha256:8850470b2a54501b42f16d4123ffaa0e8c923fb5a0708ed980430286e9d6e61e",
      "size": 2968,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-opengl.md"
    },
    {
      "digest": "sha256:1ae7dc141ce1e50c279a195fafc759f509934da6ff75f6a02b3a5ad8e6ff850b",
      "size": 2077,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-php.md"
    },
    {
      "digest": "sha256:a68bfa6f039f0b68fd6b84713734278ca8c9b468fcd96a8c1bd22b2b452dcad5",
      "size": 2420,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-powershell.md"
    },
    {
      "digest": "sha256:7e08a9e09e8cfb0b148bb0d484dc291b7b3f1faae46141ff52edb5c841412714",
      "size": 2718,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-proto.md"
    },
    {
      "digest": "sha256:78688eb24f29069a149a1a16ba5c58de959a94861221bd02e063cba9af48392c",
      "size": 1912,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-python.md"
    },
    {
      "digest": "sha256:e87559d1fb19c5006a6f530e96d9abedce96f53eed43feeccedf3eafb8db3efb",
      "size": 2527,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-r.md"
    },
    {
      "digest": "sha256:1b74c2feef0723f3becc841722b9cbe775403b592e14a77dfe951106b6b36294",
      "size": 2436,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-rego.md"
    },
    {
      "digest": "sha256:f738d9daa103603c1f546d29a1d44234d9159c07cea8bf16f912f312d3fcf9b6",
      "size": 2318,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-ron.md"
    },
    {
      "digest": "sha256:d3c0628ebebf48857a8afae865deba0daebde8c20820718425630d7df10ccd32",
      "size": 2090,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-ruby.md"
    },
    {
      "digest": "sha256:d95ae6986f3fc248139be7b4fe8231550ee4305dcba24ac1689e6460671f892b",
      "size": 1074,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-rust.md"
    },
    {
      "digest": "sha256:a4207d58f8726ddfa127c0b77acd487981c46ed8246dbf65ac434537152a65f2",
      "size": 1842,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-scala.md"
    },
    {
      "digest": "sha256:d1584b78dd74e556e8eeeb92d87a1fd1535f5e45bc5e3d8660a5fb3ececb8b0f",
      "size": 2980,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-slang.md"
    },
    {
      "digest": "sha256:2732b5faaf3b569b6617ed3df24429a805620d2e05b1f0d0fafc954308dc9fa0",
      "size": 2437,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-slint.md"
    },
    {
      "digest": "sha256:378f7306ab9ea70a0cdbd6535b251e5ce248fcd3cb22f83b4213a859bd76b10c",
      "size": 2689,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-soql.md"
    },
    {
      "digest": "sha256:887024b7c39b68303628bdd469e6411950fa64cea0670b0576c857d3345c00a2",
      "size": 2969,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-spirv.md"
    },
    {
      "digest": "sha256:26a796752ffa0a3dc053ffa7d0605f4d09a9ebc262bbcc7c935b49a1d9583b75",
      "size": 2133,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-sql.md"
    },
    {
      "digest": "sha256:32bf3d3e508798fefed70f866393ffb6c5a72c46439914f9c3c75588499be89e",
      "size": 2490,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-starlark.md"
    },
    {
      "digest": "sha256:bb96a7d21c9c52a70dd1a1fb93a76b0ada08877733bfd8242e19bf5ae7d96d59",
      "size": 2650,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-swift.md"
    },
    {
      "digest": "sha256:5ee4283e0fa8f52596682773f4e8fee42e04bd32b47a8fc32ad5974f40c2baf4",
      "size": 2610,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-systemd.md"
    },
    {
      "digest": "sha256:7a369af0612f3f0c63ed4e33caf9064da91e7449511ae3a0adf999696b654690",
      "size": 2628,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-terraform.md"
    },
    {
      "digest": "sha256:d2bf16b139ee858cf53914d22597a99e567d5da7588466b215233b5517460fac",
      "size": 2297,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-toml.md"
    },
    {
      "digest": "sha256:d5b5b8cc3745f00c895519309f5e2503ffaaeef947fa368be53bc86169ec95b9",
      "size": 2763,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-triton.md"
    },
    {
      "digest": "sha256:f068db9a6f551285327d76fd61eaba0457489ae6eedfba25fea01544cbc39604",
      "size": 2281,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-typescript.md"
    },
    {
      "digest": "sha256:2e623f705e0d5d7e3dca5bef8c55387ef3a2d73b2508d199397284d65ecb1921",
      "size": 2371,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-typst.md"
    },
    {
      "digest": "sha256:0a5a9d35984cd6e1fafdb1aa5dc0f4bed53e4af60b28dac0e8766cf4731a0a7f",
      "size": 3689,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-unity.md"
    },
    {
      "digest": "sha256:4117529cfbc0f72e0dd708de4180f8c25e8b5ce4c93675e13566af7e66f072f5",
      "size": 3547,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-unreal.md"
    },
    {
      "digest": "sha256:2cc865aee1d47d885c49215c73105f3ca8076b02033e8551c328c12c5d2b0589",
      "size": 1249,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-verse.md"
    },
    {
      "digest": "sha256:d0db21589b4052962f97b1a275edeb391ec764a97364f0a5997cbaf97e197c75",
      "size": 2472,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-vim.md"
    },
    {
      "digest": "sha256:0416f0e42b5cdb506cdd5f3e7eab7cf2a279c7b9a617bc2ae5e6ae6cf0ed1295",
      "size": 2517,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-vimdoc.md"
    },
    {
      "digest": "sha256:365a5e713a771bc88f47227bf3166a6853e4bb182c9ded74d685d0dc0394ebfa",
      "size": 2655,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-visualforce.md"
    },
    {
      "digest": "sha256:62674b8794f2023cf8a42cbe5b06cc0db9ed335c2dda2c9beba43aac6639a553",
      "size": 1775,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-voxel.md"
    },
    {
      "digest": "sha256:c59741e960d1a351cab5fae1e179351c811ca23f719ce37b07c708ac6a4cd674",
      "size": 1813,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-vulkan.md"
    },
    {
      "digest": "sha256:089dc1d4d6edf901c08b9623bab4bdda1e3b94996c113bf3935fa34f235be53e",
      "size": 1214,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-wgsl.md"
    },
    {
      "digest": "sha256:cee7c1ed54502313b8a4f74e4c82ac513c9613453e147b6ee2222e078a6f4752",
      "size": 2400,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-yaml.md"
    },
    {
      "digest": "sha256:aef59b5b2979397e5e94b23f73157ccf0ac36a8ceb45866036839d6786669f07",
      "size": 2477,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-tiger-style-zig.md"
    },
    {
      "digest": "sha256:e4f63a6ae71276c3fff9af664bba02fdbf46f9f71be66cbad60ddf80c5f7b539",
      "size": 1881,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-twilight.md"
    },
    {
      "digest": "sha256:2461cf6a5e8fb7bf5975d5339171585c2a9abce01363723729da0a5f1749b6d4",
      "size": 1375,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-verify-current-state.md"
    },
    {
      "digest": "sha256:3709c835db0b33eced738eb0a0ae43317887522d35a2924556d5eb479e121eb7",
      "size": 4529,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-versemend.md"
    },
    {
      "digest": "sha256:2d7ead506ea3fab7f04d7b6002c1bd39246fae435c12f857e82fd95e2cb27f9e",
      "size": 2138,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-video-census.md"
    },
    {
      "digest": "sha256:1d5bf3b2e663518e9c46169f1c6d2c02ba2969b0ecaa83873f2f666294885b18",
      "size": 2563,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-video-corpus-acquisition.md"
    },
    {
      "digest": "sha256:012fbc2ec762ca7f1a8c795a997484c6898c75da8f9da1621a615d75bab3f2ce",
      "size": 2246,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-video-reference-performance-transfer.md"
    },
    {
      "digest": "sha256:0806794412b9feea9ba26d7f9271d4bacbf4f1f9180b2f5f844070c0e296c34a",
      "size": 1512,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-vongola.md"
    },
    {
      "digest": "sha256:c0f6bb0d677c3bf926d25f4503f5daafee96f2a30ddd239f231ceb33866f0594",
      "size": 1981,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-wannier.md"
    },
    {
      "digest": "sha256:aa242d40ff8385ba5e7540f03dc63250098f789c5f263390e7e0d7495ee1d5d3",
      "size": 3883,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-weighted-mesh-puppet.md"
    },
    {
      "digest": "sha256:42885363bbbc41f40d981e2865a208b81dfe35718ff034c7b06bd5e4a5d51aa7",
      "size": 622,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-wgsl-bevy-shader.md"
    },
    {
      "digest": "sha256:bf650b9a68052d66c1f105a6e77f7d091243fa6e223c0e26512f2d6008ab74dd",
      "size": 1937,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-writing-plans.md"
    },
    {
      "digest": "sha256:446319194e74932fcbc2bb2fb9912b9308b0b9a161fc07ddcca7e8380a4e313a",
      "size": 1994,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-writing-skills.md"
    },
    {
      "digest": "sha256:bd0e35c50ce58c247791f869833949db0a72341551adacf8bd66eca061e9b893",
      "size": 1833,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local-wstg-checklist.md"
    },
    {
      "digest": "sha256:674be713c9fad5c59a28fbc286ec60991363846c2ad1c35dff278c90575b8627",
      "size": 1489,
      "uri": "skill://local-skill-search/catalog/sfw/heads/local_mcp_publish_verify.md"
    },
    {
      "digest": "sha256:0cf4c4454e9a89ec58ff139020f626ab932f0d8e8ef15f25d8ff90f4af530c61",
      "size": 625,
      "uri": "skill://local-skill-search/catalog/sfw/heads/luarocks.md"
    },
    {
      "digest": "sha256:6897349f5c0d690fe7f2b65352a7dfb6e0051c6aabb59c3ff18a44c4c20fcbc4",
      "size": 5045,
      "uri": "skill://local-skill-search/catalog/sfw/knowledge-meta.md"
    },
    {
      "digest": "sha256:80c4b6b3139384877f037c2e1a19b55380d53535d27a1834e8352821478440fc",
      "size": 1039,
      "uri": "skill://local-skill-search/catalog/sfw/life-and-learning.md"
    },
    {
      "digest": "sha256:8ef661e59aea3de738ca521c2d164a3ec8d276455ab15093b80fde0c2166dab3",
      "size": 5825,
      "uri": "skill://local-skill-search/catalog/sfw/media-production.md"
    },
    {
      "digest": "sha256:daa1816e1a169d0d7fc19ee7b202108803fa33a54aa912b0305773d9fb32f915",
      "size": 4691,
      "uri": "skill://local-skill-search/catalog/sfw/publishing-release.md"
    },
    {
      "digest": "sha256:ebbbad31bc188661735d6fba314425ade65e702f690df98200fa0f7e8f07f953",
      "size": 5639,
      "uri": "skill://local-skill-search/catalog/sfw/research-writing.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-skill-search/flake.lock"
    },
    {
      "digest": "sha256:a81e4d897a82555eb2ba5de0223c2a0540a078189615f1b1bb9b1b4bf8b8c8dc",
      "size": 1554,
      "uri": "skill://local-skill-search/flake.nix"
    },
    {
      "digest": "sha256:23dc20a175825683aad8545283d7add4e3c29b6e2a61f1184ef07e49331fb743",
      "size": 98,
      "uri": "skill://local-skill-search/rust-toolchain.toml"
    },
    {
      "digest": "sha256:b8114f1b11092d05234227e8f6c55f1d105c2de4012639409e97346d59906bc7",
      "size": 546,
      "uri": "skill://local-skill-search/skill.yaml"
    },
    {
      "digest": "sha256:44769f4f28b6cdc535839b1ba2b68a2d517e1b772685c6ddd2c4468ef80d7c10",
      "size": 14259,
      "uri": "skill://local-skill-search/src/gates.rs"
    },
    {
      "digest": "sha256:d2ecfb1489314cad78a81395434beea43759845200ae34067683c97ce6f33af4",
      "size": 44903,
      "uri": "skill://local-skill-search/src/generate.rs"
    },
    {
      "digest": "sha256:8e80086b81cb67c2f256315001e89c5a67c6c3c5d5527f32dd12e5dca273fd95",
      "size": 9141,
      "uri": "skill://local-skill-search/src/json.rs"
    },
    {
      "digest": "sha256:bb476da66a1a654b997ffe87c29f22667d342ad87a0ee2a1f8ad4659de442aec",
      "size": 5394,
      "uri": "skill://local-skill-search/src/main.rs"
    },
    {
      "digest": "sha256:d06dc7f3d49f7adca2ffc1c0d1c0f2c04e30c828fd53c99012e1f57ed4d0cc81",
      "size": 24067,
      "uri": "skill://local-skill-search/src/search.rs"
    },
    {
      "digest": "sha256:516c12ee8b3e59323ed07f09159807df41c3b5a602d9a587f9d1869e16c4783e",
      "size": 3632,
      "uri": "skill://local-skill-search/src/sha256.rs"
    },
    {
      "digest": "sha256:14bf9e74f35bff4244690427e0e955aad9fec2798bb7326745378c2055b8afe0",
      "size": 7190,
      "uri": "skill://local-skill-search/src/text.rs"
    },
    {
      "digest": "sha256:6d258fce6a1512011cf409367b1f462ba0c90d5f689e221a6209b83feb794f2a",
      "size": 4432,
      "uri": "skill://local-skill-search/tests/recall_battery.json"
    }
  ],
  "frontmatter": {
    "description": "Search the derived skill catalog and NOMINATE candidate skills for a task: the catalog is a sharded artefact generated from the fleet skill census (276 canonical skills), split into SFW and NSFW scopes that are never merged (Bloch law — an NSFW-classified skill never appears in the SFW shard). A search reads a small index plus one to three category shards and returns a ranked nomination list carrying the census's own metadata (name, description, member, side classification, path). This skill nominates only: it never executes, loads, or edits a skill. Zero-dependency Rust tool (skill-catalog). Use when starting a task and the right estate skill is not already known, when several skills are confusable, or when checking whether a capability exists in the fleet at all. Explicitly NOT an MCP tool: no state, no enforcement, no daemon.",
    "name": "local-skill-search"
  },
  "uri": "skill://local-skill-search/SKILL.md"
}
```

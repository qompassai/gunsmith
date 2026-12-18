# skill-card: local-firebase-basics

Provides foundational Firebase CLI setup, CLI installation, version checks (`firebase-tools@latest --version`), CLI login (including --no-localhost), project creation, project selection (`firebase use`), and app config file downloads (`google-services.json`, `GoogleService-Info.plist`). Use ONLY for CLI login, project creation/switching, or downloading app config files. Don't use for Firebase Hosting deploy, Firestore, Auth, App Hosting, Data Connect, Crashlytics, or Remote Config.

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
    "skill_md_sha256": "d548aa06f657b535c5306093188e771d812417e9f6c56916b27ba9c808a824fd"
  },
  "files": [
    {
      "digest": "sha256:cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30",
      "size": 11358,
      "uri": "skill://local-firebase-basics/LICENSE"
    },
    {
      "digest": "sha256:d548aa06f657b535c5306093188e771d812417e9f6c56916b27ba9c808a824fd",
      "size": 9257,
      "uri": "skill://local-firebase-basics/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-firebase-basics/flake.lock"
    },
    {
      "digest": "sha256:bf50a004fd8675cdedc988dc520f162c054344a3589b074efc845afdaa5a079b",
      "size": 1556,
      "uri": "skill://local-firebase-basics/flake.nix"
    },
    {
      "digest": "sha256:331879aeaa8190282955e651b58b03166d70e3813e734a06b8a38e2701c067c2",
      "size": 8097,
      "uri": "skill://local-firebase-basics/references/android_setup.md"
    },
    {
      "digest": "sha256:8e941459049a4dc6352bf9d36e25a6c9c1ddb67a73ed5050fb9ed0cf47781578",
      "size": 464,
      "uri": "skill://local-firebase-basics/references/firebase-cli-guide.md"
    },
    {
      "digest": "sha256:fdcab600ae7f7e3219992377cf0f57c4964762c0067b6d85458e4866beb42ebf",
      "size": 692,
      "uri": "skill://local-firebase-basics/references/firebase-service-init.md"
    },
    {
      "digest": "sha256:f0a61024be215cfcd1a8eecb8c3cc121119801250df694ea19747426b0e82766",
      "size": 4839,
      "uri": "skill://local-firebase-basics/references/flutter_setup.md"
    },
    {
      "digest": "sha256:5ea95a6a5e0dc41f2531517ab03459f4fff2353269a13d75302062ab25480d6e",
      "size": 6730,
      "uri": "skill://local-firebase-basics/references/ios_setup.md"
    },
    {
      "digest": "sha256:70b5f97a3cd3695279c3b2b87628d21fd056f4f273a702024f3a96dacc23f5e2",
      "size": 2741,
      "uri": "skill://local-firebase-basics/references/local-env-setup.md"
    },
    {
      "digest": "sha256:5ebd9863f1ce2e589c1d7da223e0fc1516b45c5400c6db6630875ebe2e7750bb",
      "size": 1311,
      "uri": "skill://local-firebase-basics/references/refresh/android_studio.md"
    },
    {
      "digest": "sha256:950112e4c005e687b97624e8de059d793836c8b598ce31231cdbe07812d8fcaa",
      "size": 2119,
      "uri": "skill://local-firebase-basics/references/refresh/antigravity.md"
    },
    {
      "digest": "sha256:b68ca998270fea887cb7a812fc1913477148c5523a4ab60a6d3bbf6684d151e2",
      "size": 380,
      "uri": "skill://local-firebase-basics/references/refresh/claude.md"
    },
    {
      "digest": "sha256:c62e5b0d2c82031f0699a5ac5968c06d133278ba2d73bfc30661c69fc1ee30f3",
      "size": 482,
      "uri": "skill://local-firebase-basics/references/refresh/gemini-cli.md"
    },
    {
      "digest": "sha256:cecf376199694cf5bd8a14875e70a06d4f47da9a8aa4c1bf62da4b43e7b2fda9",
      "size": 2302,
      "uri": "skill://local-firebase-basics/references/refresh/other-agents.md"
    },
    {
      "digest": "sha256:ceebf53af3c7d66918a94478fcfb594c66da689841a13ba9574604f24e5c21c6",
      "size": 658,
      "uri": "skill://local-firebase-basics/references/setup/android_studio.md"
    },
    {
      "digest": "sha256:09bc7ef70475a0d4e5ac45302175dd3c6a83d37a01bb8025a19155a14894c2e0",
      "size": 3398,
      "uri": "skill://local-firebase-basics/references/setup/antigravity.md"
    },
    {
      "digest": "sha256:3558eaaa82b62d3dbf0892a156724f269308e01f1c76c2256623a431c658a9a3",
      "size": 1927,
      "uri": "skill://local-firebase-basics/references/setup/claude_code.md"
    },
    {
      "digest": "sha256:4a5432be276bd534f1b20385029d93ac5c207f36e429e304dfe6ae061252dc4e",
      "size": 3112,
      "uri": "skill://local-firebase-basics/references/setup/cursor.md"
    },
    {
      "digest": "sha256:736d0689c23e4aff1c0de3286c9e0f99af0a0e7e3587ecadd9415b779c59efa9",
      "size": 2037,
      "uri": "skill://local-firebase-basics/references/setup/gemini_cli.md"
    },
    {
      "digest": "sha256:65cc9421a3dd8706f84742bfb763fd097b6e825e6e9b30140c5d4cf0df599b99",
      "size": 3428,
      "uri": "skill://local-firebase-basics/references/setup/github_copilot.md"
    },
    {
      "digest": "sha256:7efba30dffd81acb2d63490c26f1001aea57485bf9a231e7688bc9e8da27d657",
      "size": 3486,
      "uri": "skill://local-firebase-basics/references/setup/other_agents.md"
    },
    {
      "digest": "sha256:a9cf84d4226f1e5864607d8019b21b5128c24620e01513fe802bbbb50e5ca026",
      "size": 4020,
      "uri": "skill://local-firebase-basics/references/web_setup.md"
    }
  ],
  "frontmatter": {
    "description": "Provides foundational Firebase CLI setup, CLI installation, version checks (`firebase-tools@latest --version`), CLI login (including --no-localhost), project creation, project selection (`firebase use`), and app config file downloads (`google-services.json`, `GoogleService-Info.plist`). Use ONLY for CLI login, project creation/switching, or downloading app config files. Don't use for Firebase Hosting deploy, Firestore, Auth, App Hosting, Data Connect, Crashlytics, or Remote Config.",
    "name": "local-firebase-basics"
  },
  "uri": "skill://local-firebase-basics/SKILL.md"
}
```

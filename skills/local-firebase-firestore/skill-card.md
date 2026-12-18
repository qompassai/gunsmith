# skill-card: local-firebase-firestore

Sets up, manages, queries, and configures Cloud Firestore databases (Standard/Enterprise edition), including data modeling, security rules, indexes, and SDK integrations (Web, Admin, Python, iOS, Android, Flutter). Use when adding or migrating app databases, creating/listing Firestore databases, defining data models/indexes, writing SDK queries, or integrating Firestore SDKs. For authoring or modifying Firestore Security Rules (firestore.rules), delegate to the firestore-rules-author subagent if subagent delegation is available, or use firestore-rules-creation otherwise. Don't use for Data Connect, BigQuery, or standalone Hosting, Auth, Storage/GCS, Crashlytics, or Functions tasks.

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
    "skill_md_sha256": "7ee4f9dbda639fbb3f578bd4441cdb02e955eaa9c0eb59de67acd45f3fe40fa2"
  },
  "files": [
    {
      "digest": "sha256:cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30",
      "size": 11358,
      "uri": "skill://local-firebase-firestore/LICENSE"
    },
    {
      "digest": "sha256:7ee4f9dbda639fbb3f578bd4441cdb02e955eaa9c0eb59de67acd45f3fe40fa2",
      "size": 6977,
      "uri": "skill://local-firebase-firestore/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-firebase-firestore/flake.lock"
    },
    {
      "digest": "sha256:2b94bdb16bed6642d764f78e7de17d35feadca4f11b36f088096d399ab2752e1",
      "size": 1211,
      "uri": "skill://local-firebase-firestore/flake.nix"
    },
    {
      "digest": "sha256:994585d99c147bced2c413a33579d09667c652dbe8a9b02d1ea91a6dfb31dca7",
      "size": 9920,
      "uri": "skill://local-firebase-firestore/references/enterprise/android_sdk_usage.md"
    },
    {
      "digest": "sha256:3703a4a5671395d564cfa55b2127fdcdd05ba9c2d45d2e259beeeed5b9e5bb94",
      "size": 2898,
      "uri": "skill://local-firebase-firestore/references/enterprise/data_model.md"
    },
    {
      "digest": "sha256:56915ee88796b65656e5dbbf2fce433615231b4705d07e41ebc998e19eef5e8d",
      "size": 4761,
      "uri": "skill://local-firebase-firestore/references/enterprise/flutter_setup.md"
    },
    {
      "digest": "sha256:3de922b4c18a32a78f223367bb8da655272ab5012c0cb0e26363b2d460f0ba92",
      "size": 3972,
      "uri": "skill://local-firebase-firestore/references/enterprise/indexes.md"
    },
    {
      "digest": "sha256:9e6fc564e0e716aebf451845b1fe5bd64a7ad5348c9d1173c2290c0391268247",
      "size": 5970,
      "uri": "skill://local-firebase-firestore/references/enterprise/ios_setup.md"
    },
    {
      "digest": "sha256:5f7554a797412fbc1f819aace51b5966c99253d63f608bcc4ddd910281a6fad5",
      "size": 3255,
      "uri": "skill://local-firebase-firestore/references/enterprise/provisioning.md"
    },
    {
      "digest": "sha256:cecb1efc10f2da5e603d15a36ee473e91f264d0efb68f94363063555a4376b0a",
      "size": 3061,
      "uri": "skill://local-firebase-firestore/references/enterprise/python_sdk_usage.md"
    },
    {
      "digest": "sha256:196737ae456c907e7a315b259406fe424fe0e75c0d8508bfa0f5ff5da2578341",
      "size": 4760,
      "uri": "skill://local-firebase-firestore/references/enterprise/web_sdk_usage.md"
    },
    {
      "digest": "sha256:4245b24574f5335a3b2e542388bb24bc8567353ef561381746b5998f36fbed90",
      "size": 6762,
      "uri": "skill://local-firebase-firestore/references/standard/android_sdk_usage.md"
    },
    {
      "digest": "sha256:cd990f1cb760d5b3b5cc5f627da478b4b7bbf0fd9011d126b9c70b3626dde50d",
      "size": 4608,
      "uri": "skill://local-firebase-firestore/references/standard/flutter_setup.md"
    },
    {
      "digest": "sha256:6581183f1b4d2cadef81a600e192b346983c9a4bbc8ef3b806531907136025db",
      "size": 3439,
      "uri": "skill://local-firebase-firestore/references/standard/indexes.md"
    },
    {
      "digest": "sha256:0e327d20a725bfe2dc151b08182540b1f4b208e0119b44b85f680085d628a071",
      "size": 5376,
      "uri": "skill://local-firebase-firestore/references/standard/ios_setup.md"
    },
    {
      "digest": "sha256:b953078ffeb93cc5a82aa8f1f95c49aab026e6d1dede9a25bc229a5110fc77cf",
      "size": 2899,
      "uri": "skill://local-firebase-firestore/references/standard/provisioning.md"
    },
    {
      "digest": "sha256:1cf1a78158a8be6e02bbf43d8f33bb4b15d88803924ba88e624e762f5e57e15a",
      "size": 4547,
      "uri": "skill://local-firebase-firestore/references/standard/web_sdk_usage.md"
    }
  ],
  "frontmatter": {
    "description": "Sets up, manages, queries, and configures Cloud Firestore databases (Standard/Enterprise edition), including data modeling, security rules, indexes, and SDK integrations (Web, Admin, Python, iOS, Android, Flutter). Use when adding or migrating app databases, creating/listing Firestore databases, defining data models/indexes, writing SDK queries, or integrating Firestore SDKs. For authoring or modifying Firestore Security Rules (firestore.rules), delegate to the firestore-rules-author subagent if subagent delegation is available, or use firestore-rules-creation otherwise. Don't use for Data Connect, BigQuery, or standalone Hosting, Auth, Storage/GCS, Crashlytics, or Functions tasks.",
    "name": "local-firebase-firestore"
  },
  "uri": "skill://local-firebase-firestore/SKILL.md"
}
```

# Sources

Detail for `TIGER_STYLE_JAVA.md`. Open when verifying a version, JEP, or tool claim, or refreshing the guide's dated landscape.

## References

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the document
structure and engineering priorities. Its language-specific rules are adapted,
not mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language/tool references (reviewed 2026-10-14; use documentation matching your
pinned version):

- **[J1]** [OpenJDK JDK 25u update page (25.0.4 GA July 21, 2026; 25.0.5 then scheduled October 20, 2026)](https://wiki.openjdk.org/spaces/JDKUpdates/pages/170131468/JDK+25u)
- **[J2]** [Oracle consolidated JDK 25 release notes (25.0.4, July 21, 2026)](https://www.oracle.com/java/technologies/javase/25all-relnotes.html)
- **[J3]** [OpenJDK JDK 21u update page (21.0.12 GA July 21, 2026; 21.0.13 then scheduled October 20, 2026)](https://wiki.openjdk.org/spaces/JDKUpdates/pages/115146759/JDK+21u)
- **[J4]** [Oracle consolidated JDK 21 release notes (21.0.12; security baseline for JDK 17 is 17.0.20)](https://www.oracle.com/java/technologies/javase/21all-relnotes.html)
- **[J5]** [JDK 27 (OpenJDK project page)](https://openjdk.org/projects/jdk/27/) — JDK 27 feature set and GA (September 15, 2026): JEP 523 G1 default, JEP 527 post-quantum TLS, JEP 533 structured concurrency seventh preview, JEP 534 compact headers, JEP 536 JFR redaction; the individual JEP texts are in the OpenJDK JEP index under `openjdk.org/jeps/<number>`.
- **[J6]** [JSpecify 1.0.0 — the consensus nullness annotations (`@Nullable`, `@NonNull`, `@NullMarked`, `@NullUnmarked`); 1.0.1 is a documentation/build-only follow-up](https://github.com/jspecify/jspecify/releases/tag/v1.0.0)
- **[J7]** [JEP 533: Structured Concurrency (Seventh Preview)](https://openjdk.org/jeps/533) — structured concurrency under JEP 533 and its API changes.
- **[J8]** [google-java-format releases (the estate pin is 2.0.0, refreshed 2026-12-12; the 1.36.1 release notes record that it requires a JDK 21+ runtime and the documented `jdk.compiler` `--add-exports`)](https://github.com/google/google-java-format/releases)
- **[J9]** [palantir-java-format releases (the maintained google-java-format fork considered in §23; 2.96.0, July 2026)](https://github.com/palantir/palantir-java-format/releases)
- **[J10]** [Oracle JDK 21 licensing change at the October 20, 2026 CPU (NFTC → OTN) and the OpenJDK-build alternatives](http://dev.to/jamilxt/oracle-jdk-21-goes-paid-on-october-20-temurin-vs-corretto-vs-jdk-25-and-how-to-choose-28fo)
- **[J11]** [JUnit](https://junit.org/) — JUnit 6 is the current generation of the framework; it requires Java 17 (and Kotlin 2.1 or above), which the §2 floor already exceeds.
- **[J12]** [Eclipse JDT LS download area (1.61.0 was the latest milestone at the 2026-10-14 review, September 2026; 1.62.0 snapshots followed)](https://download.eclipse.org/jdtls/snapshots/)

Feature-level JEP references cited in the text by number: JEP 290
(deserialization filters), JEP 394 (pattern matching for `instanceof`),
JEP 395 (records), JEP 400 (UTF-8 by default), JEP 409 (sealed classes),
JEP 431 (sequenced collections), JEP 440 (record patterns), JEP 441
(pattern matching for `switch`), JEP 444 (virtual threads), JEP 491
(synchronize virtual threads without pinning), JEP 505/525/533
(structured concurrency previews), JEP 543 (structured concurrency
finalization, proposed for JDK 28 — not delivered). JEP texts live in
the OpenJDK JEP index under `openjdk.org/jeps/<number>`.

The numeric limits, naming choices, function-size review threshold, and example
API are this guide's policy choices, not claims that the language specification
mandates them. Toolchain validation scope is recorded in [VALIDATION.md](VALIDATION.md).

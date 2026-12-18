# Arch Linux Toolchain and Repository Layout

Detail for `TIGER_STYLE_JAVA.md` §27: validation recipes and the suggested
repository layout. The Arch rules themselves are in the main guide §27 and
expanded in `practice-and-tooling.md`. Open when setting up or validating a
Java project on primo/Arch, or laying out a new repository.

## Validation Recipes

Recipes, not automatic installation scripts. Run project build code only
after reviewing the repository and its dependencies.

```sh
java -version
archlinux-java status
./gradlew --version
# Format check with the pinned formatter (equivalently: ./gradlew spotlessCheck).
# The --add-exports flags are the formatter's documented requirement on JDK 16+.
java --add-exports jdk.compiler/com.sun.tools.javac.api=ALL-UNNAMED \
     --add-exports jdk.compiler/com.sun.tools.javac.code=ALL-UNNAMED \
     --add-exports jdk.compiler/com.sun.tools.javac.file=ALL-UNNAMED \
     --add-exports jdk.compiler/com.sun.tools.javac.parser=ALL-UNNAMED \
     --add-exports jdk.compiler/com.sun.tools.javac.tree=ALL-UNNAMED \
     --add-exports jdk.compiler/com.sun.tools.javac.util=ALL-UNNAMED \
     -jar google-java-format-2.0.0-all-deps.jar --dry-run --set-exit-if-changed src/main/java
./gradlew test
java -cp build/classes/java/main ai.qompass.examples.BoundedSum
```

Gradle's `Test` tasks and Maven's Surefire enable assertions by default,
while production launches do not (§4): verify the production launch line
matches its runbook — no accidental `-ea`, no assert-only invariant.

## Suggested Repository Layout

A minimal Gradle repository can place this guide at
`docs/TIGER_STYLE_JAVA.md`, production code under `src/main/java`,
tests under `src/test/java` mirroring the package tree, and the build's
pins where the build reads them: `gradle/wrapper/` and
`gradle/libs.versions.toml` (or `gradle/verification-metadata.xml`)
under version control, `settings.gradle.kts` and `build.gradle.kts` at
the root. Maven projects substitute `pom.xml` plus `.mvn/wrapper/`.
Optional real media belongs in `docs/assets/`.

In this downloadable collection, the guide is at the archive root and its
reference source is `examples/BoundedSum.java`. Relative links work when the archive is extracted
as a whole. No image/video files are required. Treat the example as a teaching
module and adapt its file/package layout before adding it to a production repo.

Keep generated binaries, build outputs, caches, credentials, and test
scratch directories out of version control (`build/`, `.gradle/`,
`target/` are never committed). Record tool versions in CI logs,
with environment values redacted.

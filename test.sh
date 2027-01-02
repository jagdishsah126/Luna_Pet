#!/bin/bash
set -eu
cd "$(dirname "$0")"
mkdir -p out
java -cp "$SDK/kt/*" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -no-reflect -classpath "$SDK/kt/kotlin-stdlib.jar" src/Rules.kt src/CompanionRules.kt Test.kt -d out/tests.jar
java -cp "out/tests.jar:$SDK/kt/kotlin-stdlib.jar" np.com.jagdishsah.luna.play.TestKt

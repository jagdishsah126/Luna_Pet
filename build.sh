#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$SDK/android-15:$PATH"
jar="$SDK/android-35/android.jar"
mkdir -p out
kot(){ java -cp "$SDK/kt/*" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -no-reflect -jvm-target 1.8 -classpath "$jar:$SDK/kt/kotlin-stdlib.jar" "$@"; }
aapt2 compile --dir res -o out/res.zip
aapt2 link -I "$jar" --manifest AndroidManifest.xml -A assets -o out/base.apk out/res.zip
kot src/*.kt -d out/app.jar
d8 --min-api 26 --lib "$jar" --output out out/app.jar "$SDK/kt/kotlin-stdlib.jar" >out/dex.log 2>&1 || { tail out/dex.log; exit 1; }
(cd out && zip -q base.apk classes*.dex)
zipalign -f 4 out/base.apk out/aligned.apk
apksigner sign --ks "$KEYSTORE" --ks-pass env:KSPASS --out ../Luna-Fox-Android-1.1.0.apk out/aligned.apk
apksigner verify --verbose ../Luna-Fox-Android-1.1.0.apk

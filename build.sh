#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$SDK/android-15:$PATH"
jar="$SDK/android-35/android.jar"
mkdir -p out
version=$(sed -n 's/.*android:versionName="\([^"]*\)".*/\1/p' AndroidManifest.xml)
manifest=AndroidManifest.xml
apk="../Luna-Fox-Android-$version.apk"
if [[ "${PREVIEW:-0}" == 1 ]]; then
  # A disposable-key build must not masquerade as an update to the stable app.
  sed -e 's/package="np.com.jagdishsah.luna.play"/package="np.com.jagdishsah.luna.play.preview"/' \
      -e 's/android:name="\.Home"/android:name="np.com.jagdishsah.luna.play.Home"/g' \
      -e 's/android:name="\.Fox"/android:name="np.com.jagdishsah.luna.play.Fox"/g' \
      -e 's/android:name="\.Reels"/android:name="np.com.jagdishsah.luna.play.Reels"/g' \
      -e 's/android:name="\.Boot"/android:name="np.com.jagdishsah.luna.play.Boot"/g' \
      -e 's/android:label="Luna Play"/android:label="Luna Play Preview"/' \
      -e 's/android:label="Luna Reel gestures"/android:label="Luna Preview Reel gestures"/' \
      AndroidManifest.xml > out/preview-manifest.xml
  manifest=out/preview-manifest.xml
  apk="../Luna-Fox-Android-$version-preview.apk"
fi
kot(){ java -cp "$SDK/kt/*" org.jetbrains.kotlin.cli.jvm.K2JVMCompiler -no-stdlib -no-reflect -jvm-target 1.8 -classpath "$jar:$SDK/kt/kotlin-stdlib.jar" "$@"; }
aapt2 compile --dir res -o out/res.zip
aapt2 link -I "$jar" --manifest "$manifest" -A assets -o out/base.apk out/res.zip
kot src/*.kt -d out/app.jar
d8 --min-api 26 --lib "$jar" --output out out/app.jar "$SDK/kt/kotlin-stdlib.jar" >out/dex.log 2>&1 || { tail out/dex.log; exit 1; }
(cd out && zip -q base.apk classes*.dex)
zipalign -f 4 out/base.apk out/aligned.apk
apksigner sign --ks "$KEYSTORE" --ks-pass env:KSPASS --out "$apk" out/aligned.apk
apksigner verify --verbose "$apk"

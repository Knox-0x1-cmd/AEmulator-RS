# The app writes crash logs itself, so keep mapped line information readable.
-keepattributes SourceFile,LineNumberTable
-renamesourcefileattribute SourceFile

# Desktop-only code paths inside these archive libraries are never reached on Android, but the
# missing java.awt/javax classes still make R8 stop without these.
-dontwarn org.apache.commons.compress.**
-dontwarn org.tukaani.xz.**
-dontwarn org.brotli.**
-dontwarn com.github.junrar.**

# JNI finds these by their Java names: rename the class or the method and the lookup fails, which
# turns into a silent fallback or a dead native path. Keep the whole classes, not only the methods.
-keep class app.aemu.core.RustCore { *; }
-keep class app.aemu.core.GlHost { *; }
-keep class app.aemu.core.HostNative { *; }
-keep class dev.lk.dhd.Slot { *; }
-keep class dev.lk.dhd.BinderSlot { *; }
-keep class dev.lk.dhd.GlSlot { *; }
-keep class dev.lk.m7sense.GlBridge { *; }

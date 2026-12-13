# The app writes crash logs itself, so keep mapped line information readable.
-keepattributes SourceFile,LineNumberTable
-renamesourcefileattribute SourceFile

# R8 fails the build on classes that are referenced but genuinely absent. Each of these is optional
# by design: the archive libraries reach for a desktop-only class or a logging binding that Android
# never loads, and the code that uses them is never reached. `-dontwarn` matches the missing class
# name, not the class that references it.
-dontwarn java.awt.**
-dontwarn javax.imageio.**
-dontwarn javax.swing.**
-dontwarn org.apache.commons.compress.**
-dontwarn org.tukaani.xz.**
-dontwarn org.brotli.**
-dontwarn com.github.junrar.**
# slf4j ships without a binding on purpose: LoggerFactory catches the missing binder and falls back
# to a no-op logger.
-dontwarn org.slf4j.**

# JNI finds these by their Java names: rename the class or the method and the lookup fails, which
# turns into a silent fallback or a dead native path. Keep the whole classes, not only the methods.
-keep class app.aemu.core.RustCore { *; }
-keep class app.aemu.core.GlHost { *; }
-keep class app.aemu.core.HostNative { *; }
-keep class dev.lk.dhd.Slot { *; }
-keep class dev.lk.dhd.BinderSlot { *; }
-keep class dev.lk.dhd.GlSlot { *; }
-keep class dev.lk.m7sense.GlBridge { *; }

# The app writes crash logs itself, so keep mapped line information readable.
-keepattributes SourceFile,LineNumberTable
-renamesourcefileattribute SourceFile

# Desktop-only code paths inside these archive libraries are never reached on Android, but the
# missing java.awt/javax classes still make R8 stop without these.
-dontwarn org.apache.commons.compress.**
-dontwarn org.tukaani.xz.**
-dontwarn org.brotli.**

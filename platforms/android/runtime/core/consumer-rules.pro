# The Rust core is reached through JNA, which works by reflection: it binds the
# generated Library interface's methods to native symbols by name, reads
# Structure fields by name, and looks up callback methods by name. If R8 renames
# or removes any of them, the app crashes at the first call with
# "Can't obtain peer field ID for class com.sun.jna.Pointer".
-keep class com.sun.jna.** { *; }
-keep class * implements com.sun.jna.** { *; }
-keep class io.nativeblocks.runtime.ffi.** { *; }

# JNA's desktop helpers reference AWT, which Android does not have.
-dontwarn java.awt.**

package org.pawbit.app;

final class Core {
    static { System.loadLibrary("pawbit_android"); }
    static native void load(String state);
    static native String snapshot();
    static native void tap();
    static native long get(int field);
    static native int owned(int kind, int id);
    static native int select(int kind, int id);
    static native int chest(int rare, long now);
    static native int[] frame(int skin, int pose, int decor);
    private Core() {}
}

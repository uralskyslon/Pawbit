package org.pawbit.app;

final class Core {
    static { System.loadLibrary("pawbit_android"); }
    static native void load(String state);
    static native String snapshot();
    static native void tap();
    static native long petGet(int field);
    static native int petInteract(int action);
    static native int petSetKind(int kind);
    static native long get(int field);
    static native int owned(int kind, int id);
    static native int select(int kind, int id);
    static native int chest(int rare, long now);
    static native int[] frame(int skin, int pose, int decor);
    static native String atelierName(int index);
    static native int[] atelierFrame(int skin, int decor, int customSkin, int hat, int pose);
    static native String mobileName(int id);
    static native int mobileGet(int field);
    static native int mobileSelect(int id);
    static native void mobileClear(int kind);
    static native int themeColor();
    static native int mobileColor(int id);
    static native int[] mobileFrame(int id,int pose);
    static native int[] decorLayer(int decor,int hat);
    private Core() {}
}

package org.pawbit.app;

public final class CoreSmoke {
    public static void main(String[] args) {
        Core.load("");
        for (int i = 0; i < 7000; i++) Core.tap();
        if (Core.get(0) != 7000 || Core.get(1) != 7000) throw new AssertionError("counter");
        if (Core.frame(0, 0, 0).length != 144 * 112) throw new AssertionError("frame");
        if (Core.chest(0, 100) < 0 || Core.chest(0, 101) >= 0) throw new AssertionError("common");
        if (Core.chest(1, 101) < 0) throw new AssertionError("independent rare");
        String save = Core.snapshot();
        Core.load("");
        Core.load(save);
        if (Core.get(0) != 7000 || Core.get(2) != 0) throw new AssertionError("restore");
        System.out.println("JNI smoke passed");
    }
}

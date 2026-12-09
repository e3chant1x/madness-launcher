package com.e3chant1x.madnessui;

import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;

public final class MadnessNative {
    public static boolean loaded = false;
    public static boolean initialized = false;

    static {
        try {
            System.loadLibrary("madness_ingame_ui");
            loaded = true;
        } catch (Throwable ignored) {
            try {
                boolean isWin = System.getProperty("os.name", "").toLowerCase().contains("win");
                String libName = isWin ? "madness_ingame_ui.dll" : "libmadness_ingame_ui.so";
                String suffix = isWin ? ".dll" : ".so";
                try (InputStream in = MadnessNative.class.getResourceAsStream("/natives/" + libName)) {
                    if (in != null) {
                        Path tmp = Files.createTempFile("madness_ingame_ui_", suffix);
                        tmp.toFile().deleteOnExit();
                        Files.copy(in, tmp, StandardCopyOption.REPLACE_EXISTING);
                        System.load(tmp.toAbsolutePath().toString());
                        loaded = true;
                    } else {
                        System.err.println("[MadnessUI] Embedded native not found: /natives/" + libName);
                    }
                }
            } catch (Throwable t) {
                System.err.println("[MadnessUI] Native load failed: " + t);
            }
        }
    }

    public static native void init(String packName, String playerName, String gameDir);
    public static native void onMouseMove(float x, float y);
    public static native void onMouseButton(int button, boolean pressed);
    public static native void onCharInput(int codepoint);
    public static native void onKeySpecial(int key, boolean pressed);
    public static native void updateHudState(float hp, float maxHp, int food, int armor, int xpLvl, float xpProg, int slot, String hotbarNames);
    public static native int renderFrame(int width, int height, float scale, int screenMode);
    public static native String pollCommand();
}

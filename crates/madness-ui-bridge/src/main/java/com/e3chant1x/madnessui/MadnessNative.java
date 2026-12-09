package com.e3chant1x.madnessui;

public final class MadnessNative {
    public static boolean loaded = false;
    public static boolean initialized = false;
    static {
        try { System.loadLibrary("madness_ingame_ui"); loaded = true; }
        catch (Throwable t) { System.err.println("[MadnessUI] Native load failed: " + t); }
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

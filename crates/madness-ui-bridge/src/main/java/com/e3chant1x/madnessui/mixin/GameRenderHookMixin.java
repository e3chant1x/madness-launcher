package com.e3chant1x.madnessui.mixin;

import com.e3chant1x.madnessui.MadnessNative;
import com.e3chant1x.madnessui.ReflectiveScreenBridge;
import org.lwjgl.glfw.GLFW;
import org.lwjgl.system.MemoryStack;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Pseudo;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

import java.io.File;
import java.nio.DoubleBuffer;
import java.nio.FloatBuffer;
import java.nio.IntBuffer;

@Pseudo
@Mixin(targets = {
    "net.minecraft.client.renderer.GameRenderer",
    "net.minecraft.client.render.GameRenderer",
    "net.minecraft.class_757"
}, remap = false)
public abstract class GameRenderHookMixin {
    @Unique private static boolean madness$wasPressed = false;
    @Unique private static boolean madness$wasBs = false;
    @Unique private static boolean madness$wasDel = false;
    @Unique private static boolean madness$wasEnter = false;
    @Unique private static boolean madness$charHooked = false;
    @Unique private static org.lwjgl.glfw.GLFWCharCallback madness$prevCharCb = null;
    @Unique private static long madness$lastClickMs = 0L;
    @Unique private static int madness$lastMode = 0;

    @Unique
    private static void madness$syncBlaze3dFbo() {
        try {
            Class<?> gsm = Class.forName("com.mojang.blaze3d.platform.GlStateManager");
            for (java.lang.reflect.Method m : gsm.getDeclaredMethods()) {
                Class<?>[] pts = m.getParameterTypes();
                if (java.lang.reflect.Modifier.isStatic(m.getModifiers()) && pts.length == 2 && pts[0] == int.class && pts[1] == int.class && m.getName().contains("BindFramebuffer")) {
                    m.setAccessible(true);
                    m.invoke(null, 36160, 0);
                    break;
                }
            }
            Class<?> mcCls = Class.forName("net.minecraft.class_310");
            Object mc = mcCls.getMethod("method_1551").invoke(null);
            for (java.lang.reflect.Method m : mcCls.getDeclaredMethods()) {
                if (m.getParameterCount() == 0 && m.getReturnType().getName().endsWith("class_276")) {
                    m.setAccessible(true);
                    Object rt = m.invoke(mc);
                    if (rt != null) {
                        for (java.lang.reflect.Method bm : rt.getClass().getDeclaredMethods()) {
                            if (bm.getParameterCount() == 1 && bm.getParameterTypes()[0] == boolean.class) {
                                bm.setAccessible(true);
                                bm.invoke(rt, true);
                                break;
                            }
                        }
                    }
                    break;
                }
            }
        } catch (Throwable ignored) {}
    }



    @Inject(method = {"render", "method_3192", "func_181560_a"}, at = @At("RETURN"), require = 0)
    private void madness$onRenderEnd(CallbackInfo ci) {
        long window = GLFW.glfwGetCurrentContext();
        if (!MadnessNative.loaded || window == 0L) return;

        int mode = ReflectiveScreenBridge.detectScreenMode();
        if (mode == 0 && madness$lastMode != 0) {
            madness$lastMode = 0;
            // FBO managed cleanly by Rust GlStateGuard
        } else {
            madness$lastMode = mode;
        }

        if (!MadnessNative.initialized) {
            MadnessNative.initialized = true;
            String pack = System.getProperty("madness.pack", "Madness Pack");
            String user = System.getProperty("user.name", "Player");
            String gdir = new File(".").getAbsolutePath();
            MadnessNative.init(pack, user, gdir);
        }

        if (!madness$charHooked) {
            madness$charHooked = true;
            madness$prevCharCb = GLFW.glfwSetCharCallback(window, (win, codepoint) -> {
                if ((ReflectiveScreenBridge.detectScreenMode() != 0 && ReflectiveScreenBridge.detectScreenMode() != 5)) {
                    MadnessNative.onCharInput(codepoint);
                } else if (madness$prevCharCb != null) {
                    madness$prevCharCb.invoke(win, codepoint);
                }
            });
        }

        try (MemoryStack stack = MemoryStack.stackPush()) {
            IntBuffer fbW = stack.mallocInt(1);
            IntBuffer fbH = stack.mallocInt(1);
            FloatBuffer sx = stack.mallocFloat(1);
            FloatBuffer sy = stack.mallocFloat(1);
            GLFW.glfwGetFramebufferSize(window, fbW, fbH);
            GLFW.glfwGetWindowContentScale(window, sx, sy);

            int w = fbW.get(0);
            int h = fbH.get(0);
            float scale = Math.max(1.0f, sx.get(0));

            if (mode == 0) {
                // В мире (mode == 0): НЕ трогаем мышь и клавиатуру — 100% отдаём ванильному Minecraft (WASD, E, 1-9)!
                ReflectiveScreenBridge.syncHudToNative();
            } else {
                DoubleBuffer mx = stack.mallocDouble(1);
                DoubleBuffer my = stack.mallocDouble(1);
                GLFW.glfwGetCursorPos(window, mx, my);
                MadnessNative.onMouseMove((float) (mx.get(0) / scale), (float) (my.get(0) / scale));
                boolean pressed = GLFW.glfwGetMouseButton(window, GLFW.GLFW_MOUSE_BUTTON_LEFT) == GLFW.GLFW_PRESS;
                if (pressed != madness$wasPressed) {
                    madness$wasPressed = pressed;
                    MadnessNative.onMouseButton(0, pressed);
                }
                boolean bs = GLFW.glfwGetKey(window, GLFW.GLFW_KEY_BACKSPACE) == GLFW.GLFW_PRESS;
                if (bs != madness$wasBs) { madness$wasBs = bs; MadnessNative.onKeySpecial(259, bs); }
                boolean del = GLFW.glfwGetKey(window, GLFW.GLFW_KEY_DELETE) == GLFW.GLFW_PRESS;
                if (del != madness$wasDel) { madness$wasDel = del; MadnessNative.onKeySpecial(261, del); }
                boolean ent = GLFW.glfwGetKey(window, GLFW.GLFW_KEY_ENTER) == GLFW.GLFW_PRESS;
                if (ent != madness$wasEnter) { madness$wasEnter = ent; MadnessNative.onKeySpecial(257, ent); }
            }

            if (w > 0 && h > 0) {
                int action = MadnessNative.renderFrame(w, h, scale, mode);
                String cmd = MadnessNative.pollCommand();
                if (cmd != null && !cmd.isEmpty()) {
                    ReflectiveScreenBridge.executeCommand(cmd);
                }
                long now = System.currentTimeMillis();
                if (action != 0 && now - madness$lastClickMs > 300L) {
                    madness$lastClickMs = now;
                    ReflectiveScreenBridge.dispatch(action);
                }
            }
        }
    }
}

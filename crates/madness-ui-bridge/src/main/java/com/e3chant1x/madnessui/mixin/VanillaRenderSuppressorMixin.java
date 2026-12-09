package com.e3chant1x.madnessui.mixin;

import com.e3chant1x.madnessui.MadnessNative;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Pseudo;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Pseudo
@Mixin(targets = {
    "net.minecraft.client.gui.screens.LoadingOverlay",
    "net.minecraft.client.gui.screen.SplashOverlay",
    "net.minecraft.class_425",
    "net.minecraft.client.gui.screens.TitleScreen",
    "net.minecraft.client.gui.screen.TitleScreen",
    "net.minecraft.class_442",
    "net.minecraft.client.gui.screens.AccessibilityOnboardingScreen",
    "net.minecraft.class_424",
    "net.minecraft.client.gui.screens.PauseScreen",
    "net.minecraft.client.gui.screen.GameMenuScreen",
    "net.minecraft.class_433"
}, remap = false)
public abstract class VanillaRenderSuppressorMixin {
    @Inject(method = {"render", "method_25394"}, at = @At("HEAD"), cancellable = true, require = 0)
    private void madness$cancelVanillaRender(CallbackInfo ci) {
        if (MadnessNative.loaded) {
            ci.cancel();
        }
    }
}

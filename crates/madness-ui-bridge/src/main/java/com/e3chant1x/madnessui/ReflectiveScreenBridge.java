package com.e3chant1x.madnessui;

import java.lang.reflect.*;
import java.util.Arrays;

public final class ReflectiveScreenBridge {
    private static Object mcInstance;
    private static Class<?> screenCls;
    private static Field currentScreenField, levelField, optionsField;
    private static Method setScreenMethod, executeMethod, stopMethod;
    public static volatile boolean gameEverLoaded = false;
    private static volatile long lastCmdMs = 0L;
    private static volatile long worldLoadingStartMs = 0L;
    private static volatile String lastLoggedScreen = "";

    private static Class<?> findFirstClass(String[] c) {
        for (String name : c) { try { return Class.forName(name); } catch (Throwable ignored) {} }
        return null;
    }

    private static Field findFieldAny(Class<?> cls, String[] names) {
        for (Class<?> c = cls; c != null; c = c.getSuperclass()) {
            for (String n : names) {
                try { Field f = c.getDeclaredField(n); f.setAccessible(true); return f; } catch (Throwable ignored) {}
            }
        }
        return null;
    }

    private static void ensureInit() {
        if (mcInstance != null) return;
        try {
            Class<?> mcCls = findFirstClass(new String[]{"net.minecraft.client.Minecraft", "net.minecraft.client.MinecraftClient", "net.minecraft.class_310"});
            if (mcCls == null) return;
            for (String im : new String[]{"getInstance", "method_1551", "func_71410_x"}) {
                try { Method m = mcCls.getDeclaredMethod(im); m.setAccessible(true); mcInstance = m.invoke(null); if (mcInstance != null) break; } catch (Throwable ignored) {}
            }
            if (mcInstance == null) return;
            screenCls = findFirstClass(new String[]{"net.minecraft.client.gui.screens.Screen", "net.minecraft.client.gui.screen.Screen", "net.minecraft.class_437"});
            currentScreenField = findFieldAny(mcCls, new String[]{"screen", "currentScreen", "field_1755", "field_71462_r"});
            levelField = findFieldAny(mcCls, new String[]{"level", "world", "field_1687", "field_71441_e"});
            optionsField = findFieldAny(mcCls, new String[]{"options", "gameSettings", "field_1690", "field_71474_y"});
            for (String sm : new String[]{"setScreen", "method_1507", "func_147108_a"}) {
                try { Method m = mcCls.getDeclaredMethod(sm, screenCls); m.setAccessible(true); setScreenMethod = m; break; } catch (Throwable ignored) {}
            }
            for (String st : new String[]{"stop", "scheduleStop", "method_1592", "func_71400_g"}) {
                try { Method m = mcCls.getDeclaredMethod(st); m.setAccessible(true); stopMethod = m; break; } catch (Throwable ignored) {}
            }
            try { executeMethod = mcCls.getMethod("execute", Runnable.class); } catch (Throwable ignored) {}
        } catch (Throwable t) {
            logS1("[MadnessUI] ensureInit error: " + t);
        }
    }

    private static Field playerField;

    public static void syncHudToNative() {
        ensureInit();
        if (mcInstance == null) return;
        try {
            if (playerField == null) {
                playerField = findFieldAny(mcInstance.getClass(), new String[]{"player", "field_1724", "field_71439_g"});
            }
            Object pl = playerField != null ? playerField.get(mcInstance) : null;
            if (pl == null) return;

            float hp = 20.0f, maxHp = 20.0f, xpProg = 0.0f;
            int food = 20, armor = 0, xpLvl = 0, slot = 0;
            try { hp = ((Number) pl.getClass().getMethod("method_6032").invoke(pl)).floatValue(); } catch (Throwable ignored) {}
            try { maxHp = ((Number) pl.getClass().getMethod("method_6063").invoke(pl)).floatValue(); } catch (Throwable ignored) {}
            try { armor = ((Number) pl.getClass().getMethod("method_6096").invoke(pl)).intValue(); } catch (Throwable ignored) {}
            try {
                Object hm = pl.getClass().getMethod("method_7344").invoke(pl);
                if (hm != null) food = ((Number) hm.getClass().getMethod("method_7586").invoke(hm)).intValue();
            } catch (Throwable ignored) {}
            try {
                Field xl = findFieldAny(pl.getClass(), new String[]{"experienceLevel", "field_7520"});
                if (xl != null) xpLvl = xl.getInt(pl);
                Field xp = findFieldAny(pl.getClass(), new String[]{"experienceProgress", "field_7510"});
                if (xp != null) xpProg = xp.getFloat(pl);
            } catch (Throwable ignored) {}

            StringBuilder hb = new StringBuilder();
            try {
                Object inv = pl.getClass().getMethod("method_31548").invoke(pl);
                if (inv != null) {
                    Field sf = findFieldAny(inv.getClass(), new String[]{"selected", "field_7545"});
                    if (sf != null) slot = sf.getInt(inv);
                    Method getItem = inv.getClass().getMethod("method_5438", int.class);
                    for (int i = 0; i < 9; i++) {
                        if (i > 0) hb.append('|');
                        Object st = getItem.invoke(inv, i);
                        if (st != null) {
                            boolean empty = false;
                            try { empty = (Boolean) st.getClass().getMethod("method_7960").invoke(st); } catch (Throwable ignored) {}
                            if (!empty) {
                                int cnt = 1;
                                try { cnt = ((Number) st.getClass().getMethod("method_7947").invoke(st)).intValue(); } catch (Throwable ignored) {}
                                Object nameComp = st.getClass().getMethod("method_7964").invoke(st);
                                String nm = nameComp != null ? nameComp.toString() : "";
                                if (nm.length() > 14) nm = nm.substring(0, 14);
                                hb.append(nm.replace('|', ' '));
                                if (cnt > 1) hb.append(" x").append(cnt);
                            }
                        }
                    }
                }
            } catch (Throwable ignored) {}

            MadnessNative.updateHudState(hp, maxHp, food, armor, xpLvl, xpProg, slot, hb.toString());
        } catch (Throwable ignored) {}
    }

    public static int detectScreenMode() {
        ensureInit();
        if (mcInstance == null || currentScreenField == null) return 3;
        try {
            Object scr = currentScreenField.get(mcInstance);
            Object lvl = levelField != null ? levelField.get(mcInstance) : null;
            if (lvl != null) {
                gameEverLoaded = true;
                if (scr == null) return 0;
                String sn = scr.getClass().getName();
                if (sn.endsWith("PauseScreen") || sn.endsWith("GameMenuScreen") || sn.endsWith("IngameMenuScreen") || sn.endsWith("class_433")) {
                    return 2;
                }
                if (sn.endsWith("ReceivingLevelScreen") || sn.endsWith("class_434") || sn.endsWith("LevelLoadingScreen") || sn.endsWith("class_3928")) {
                    if (setScreenMethod != null) {
                        try { setScreenMethod.invoke(mcInstance, new Object[]{null}); } catch (Throwable ignored) {}
                    }
                    return 0;
                }
                return 5;
            }
            if (scr == null) return gameEverLoaded ? 0 : 3;
            String n = scr.getClass().getName();
            if (n.endsWith("TitleScreen") || n.endsWith("GuiMainMenu") || n.endsWith("class_442") || n.endsWith("AccessibilityOnboardingScreen") || n.endsWith("class_424")) {
                gameEverLoaded = true;
                return 1;
            }
            if (n.endsWith("ConfirmScreen") || n.endsWith("class_410") || n.endsWith("BackupConfirmScreen") || n.endsWith("class_405")) {
                try {
                    for (Class<?> c = scr.getClass(); c != null; c = c.getSuperclass()) {
                        for (Field f : c.getDeclaredFields()) {
                            f.setAccessible(true);
                            Object val = f.get(scr);
                            if (val instanceof java.util.List) {
                                for (Object item : (java.util.List<?>) val) {
                                    if (item != null && item.getClass().getName().contains("class_4185")) {
                                        Method press = item.getClass().getMethod("method_25306");
                                        press.setAccessible(true);
                                        logS1("[Java] Auto-confirming world warning screen: " + n);
                                        press.invoke(item);
                                        return 4;
                                    }
                                }
                            }
                        }
                    }
                } catch (Throwable ignored) {}
                return 4;
            }
            if (!n.equals(lastLoggedScreen)) {
                lastLoggedScreen = n;
                logS1("[Java] Screen while lvl==null: " + n);
            }
            if (n.endsWith("LevelLoadingScreen") || n.endsWith("class_3928")) {
                int pct = 0;
                try {
                    for (Field f : scr.getClass().getDeclaredFields()) {
                        if (f.getType().getName().endsWith("class_3953") || f.getType().getName().contains("ProgressTracker")) {
                            f.setAccessible(true);
                            Object tracker = f.get(scr);
                            if (tracker != null) {
                                Method mp = tracker.getClass().getMethod("method_17739");
                                mp.setAccessible(true);
                                pct = ((Number) mp.invoke(tracker)).intValue();
                            }
                            break;
                        }
                    }
                } catch (Throwable ignored) {}
                return 400 + Math.max(0, Math.min(100, pct));
            }
            if (n.endsWith("ProgressScreen") || n.endsWith("class_435") || n.endsWith("ReceivingLevelScreen") || n.endsWith("class_434") || n.endsWith("ConnectScreen") || n.endsWith("class_412")) {
                return 400;
            }
            if (!gameEverLoaded) return 3;
            if (n.endsWith("DisconnectedScreen") || n.endsWith("class_419") || n.endsWith("MultiplayerScreen") || n.endsWith("class_500")) {
                Class<?> ts = findFirstClass(new String[]{"net.minecraft.client.gui.screens.TitleScreen", "net.minecraft.class_442"});
                if (ts != null && setScreenMethod != null) {
                    setScreenMethod.invoke(mcInstance, ts.getConstructor().newInstance());
                }
            }
            if (!n.equals(lastLoggedScreen)) {
                lastLoggedScreen = n;
                logS1("[Java] Vanilla screen outside world (lvl==null) -> returning mode 1: " + n);
            }
            return 1;
        } catch (Throwable ignored) { if (!gameEverLoaded) return 3; }
        return 1;
    }

    private static void logS1(String msg) {
        System.out.println(msg);
        try (java.io.FileWriter fw = new java.io.FileWriter("/tmp/madness_stage1.log", true)) {
            fw.write(msg + "\n");
        } catch (Throwable ignored) {}
    }

    private static void dumpMethods(String tag, Class<?> cls) {
        logS1("[MadnessUI] Available methods on " + cls.getName() + " (" + tag + "):");
        for (Method m : cls.getDeclaredMethods()) {
            logS1("[MadnessUI] Method: " + m.getName() + ", Params: " + Arrays.toString(m.getParameterTypes()));
        }
    }

    private static void doJoinWorld(String folder) throws Throwable {
        if (System.currentTimeMillis() - worldLoadingStartMs < 1000L) return;
        worldLoadingStartMs = System.currentTimeMillis();
        logS1("[Java] joinWorld called for: " + folder);
        Class<?> mcCls = mcInstance.getClass();
        Runnable onCancel = new Runnable() {
            public void run() {
                worldLoadingStartMs = 0L;
                logS1("[Java] World load cancelled/returned by Minecraft");
                try {
                    Class<?> ts = findFirstClass(new String[]{"net.minecraft.client.gui.screens.TitleScreen", "net.minecraft.class_442"});
                    if (ts != null && setScreenMethod != null) setScreenMethod.invoke(mcInstance, ts.getConstructor().newInstance());
                } catch (Throwable ignored) {}
            }
        };

        Object flows = null;
        for (Method gm : mcCls.getDeclaredMethods()) {
            if (gm.getParameterCount() == 0 && gm.getReturnType().getName().endsWith("class_7196")) {
                gm.setAccessible(true);
                flows = gm.invoke(mcInstance);
                break;
            }
        }
        if (flows == null) {
            worldLoadingStartMs = 0L;
            throw new IllegalStateException("WorldOpenFlows not found");
        }

        // Способ 1 (1.21.1): открываем LevelStorage.Session (class_32 -> class_5143) и вызываем method_57782(Session, Runnable)
        try {
            Object levelStorage = null;
            for (Method gm : mcCls.getDeclaredMethods()) {
                if (gm.getParameterCount() == 0 && gm.getReturnType().getName().endsWith("class_32")) {
                    gm.setAccessible(true);
                    levelStorage = gm.invoke(mcInstance);
                    break;
                }
            }
            if (levelStorage != null) {
                Method createSession = null;
                for (Method sm : levelStorage.getClass().getDeclaredMethods()) {
                    if (sm.getParameterCount() == 1 && sm.getParameterTypes()[0] == String.class && sm.getReturnType().getName().endsWith("class_5143")) {
                        createSession = sm;
                        break;
                    }
                }
                if (createSession != null) {
                    createSession.setAccessible(true);
                    Object session = createSession.invoke(levelStorage, folder);
                    for (Method wm : flows.getClass().getDeclaredMethods()) {
                        Class<?>[] pts = wm.getParameterTypes();
                        if (!Modifier.isStatic(wm.getModifiers()) && pts.length == 2 && pts[0].isInstance(session) && pts[1] == Runnable.class && wm.getName().equals("method_57782")) {
                            wm.setAccessible(true);
                            logS1("[Java] Invoking WorldOpenFlows.method_57782(Session, onCancel) for " + folder);
                            wm.invoke(flows, session, onCancel);
                            return;
                        }
                    }
                }
            }
        } catch (Throwable t) {
            logS1("[Java] Session open attempt note: " + t + " | cause=" + t.getCause());
            if (String.valueOf(t.getCause()).contains("OverlappingFileLockException")) {
                worldLoadingStartMs = 0L;
                return;
            }
        }

        // Способ 2: method_57784(String, Runnable)
        Method fm = flows.getClass().getDeclaredMethod("method_57784", String.class, Runnable.class);
        fm.setAccessible(true);
        logS1("[Java] Invoking WorldOpenFlows.method_57784(" + folder + ", onCancel)");
        fm.invoke(flows, folder, onCancel);
    }

    private static void doCreateNewWorld(String payload, Object curScreen) throws Throwable {
        if (System.currentTimeMillis() - worldLoadingStartMs < 1000L) return;
        worldLoadingStartMs = System.currentTimeMillis();
        // payload = name|modeIdx(0=Surv,1=Creat,2=Hardcore)|diffIdx(0..3)|cheats(0/1)
        String[] parts = payload.split("\\|", -1);
        String worldName = parts.length > 0 && !parts[0].trim().isEmpty() ? parts[0].trim() : "New World";
        int modeIdx = parts.length > 1 ? Integer.parseInt(parts[1]) : 0;
        int diffIdx = parts.length > 2 ? Integer.parseInt(parts[2]) : 2;
        boolean cheats = parts.length > 3 && "1".equals(parts[3]);
        boolean hardcore = (modeIdx == 2);
        int gameTypeOrdinal = (modeIdx == 1) ? 1 : 0;

        logS1("[Java] doCreateNewWorld: name=" + worldName + " mode=" + modeIdx + " diff=" + diffIdx + " cheats=" + cheats);

        Class<?> mcCls = mcInstance.getClass();
        Object flows = null;
        for (Method gm : mcCls.getDeclaredMethods()) {
            if (gm.getParameterCount() == 0 && gm.getReturnType().getName().endsWith("class_7196")) {
                gm.setAccessible(true);
                flows = gm.invoke(mcInstance);
                break;
            }
        }
        if (flows == null) throw new IllegalStateException("WorldOpenFlows not found");

        ClassLoader cl = mcCls.getClassLoader();
        Class<?> levelSettingsCls = Class.forName("net.minecraft.class_1940", true, cl);
        Class<?> gameTypeCls = Class.forName("net.minecraft.class_1934", true, cl);
        Class<?> diffCls = Class.forName("net.minecraft.class_1267", true, cl);
        Class<?> gameRulesCls = Class.forName("net.minecraft.class_1928", true, cl);
        Class<?> dataCfgCls = Class.forName("net.minecraft.class_7712", true, cl);
        Class<?> worldOptsCls = Class.forName("net.minecraft.class_5285", true, cl);
        Class<?> presetsCls = Class.forName("net.minecraft.class_5317", true, cl);

        Object[] gameTypes = gameTypeCls.getEnumConstants();
        Object gameType = gameTypes[Math.min(gameTypeOrdinal, gameTypes.length - 1)];
        Object[] diffs = diffCls.getEnumConstants();
        Object diff = diffs[Math.max(0, Math.min(diffIdx, diffs.length - 1))];
        Object gameRules = gameRulesCls.getConstructor().newInstance();

        Object dataCfg = null;
        for (Field f : dataCfgCls.getDeclaredFields()) {
            if (Modifier.isStatic(f.getModifiers()) && f.getType() == dataCfgCls) {
                f.setAccessible(true);
                dataCfg = f.get(null);
                break;
            }
        }

        Constructor<?> lsCtor = levelSettingsCls.getConstructor(String.class, gameTypeCls, boolean.class, diffCls, boolean.class, gameRulesCls, dataCfgCls);
        Object levelSettings = lsCtor.newInstance(worldName, gameType, hardcore, diff, cheats, gameRules, dataCfg);

        Object worldOpts = worldOptsCls.getMethod("method_45541").invoke(null);

        Method createNormDims = null;
        for (Method m : presetsCls.getDeclaredMethods()) {
            if (Modifier.isStatic(m.getModifiers()) && m.getParameterCount() == 1 && m.getReturnType().getName().endsWith("class_7723")) {
                m.setAccessible(true);
                createNormDims = m;
                break;
            }
        }
        final Method dimsFactoryMethod = createNormDims;
        java.util.function.Function<Object, Object> dimsFn = new java.util.function.Function<Object, Object>() {
            public Object apply(Object registries) {
                try { return dimsFactoryMethod.invoke(null, registries); }
                catch (Throwable t) { throw new RuntimeException(t); }
            }
        };

        String folderName = worldName.replaceAll("[^a-zA-Zа-яА-Я0-9 _-]", "_");
        if (new java.io.File("saves", folderName).exists()) {
            folderName = folderName + "_" + (System.currentTimeMillis() % 10000);
        }

        if (curScreen == null || curScreen.getClass().getName().endsWith("class_424")) {
            Class<?> tsCls = findFirstClass(new String[]{"net.minecraft.client.gui.screens.TitleScreen", "net.minecraft.class_442"});
            if (tsCls != null) { try { curScreen = tsCls.getConstructor().newInstance(); } catch (Throwable ignored) {} }
        }
        Method target = null;
        for (Method m : flows.getClass().getDeclaredMethods()) {
            Class<?>[] pts = m.getParameterTypes();
            if (!Modifier.isStatic(m.getModifiers()) && (pts.length == 4 || pts.length == 5) && pts[0] == String.class && pts[1] == levelSettingsCls && pts[2] == worldOptsCls) {
                target = m;
                break;
            }
        }
        if (target == null) {
            dumpMethods("WorldOpenFlows", flows.getClass());
            throw new NoSuchMethodException("createFreshLevel not found on class_7196");
        }
        target.setAccessible(true);
        if (target.getParameterCount() == 5) {
            logS1("[Java] Invoking WorldOpenFlows." + target.getName() + " (5 args) for folder=" + folderName);
            target.invoke(flows, folderName, levelSettings, worldOpts, dimsFn, curScreen);
        } else {
            logS1("[Java] Invoking WorldOpenFlows." + target.getName() + " (4 args) for folder=" + folderName);
            target.invoke(flows, folderName, levelSettings, worldOpts, dimsFn);
        }
    }

    private static void doCreateWorld(Object curScreen) throws Throwable {
        logS1("[Java] createWorld called");
        Class<?> cwCls = findFirstClass(new String[]{"net.minecraft.client.gui.screens.worldselection.CreateWorldScreen", "net.minecraft.class_525"});
        if (cwCls == null) throw new ClassNotFoundException("CreateWorldScreen not found");
        Object parentForCw = curScreen;
        if (parentForCw != null && parentForCw.getClass().getName().endsWith("class_424")) {
            Class<?> tsCls = findFirstClass(new String[]{"net.minecraft.client.gui.screens.TitleScreen", "net.minecraft.class_442"});
            if (tsCls != null) parentForCw = tsCls.getConstructor().newInstance();
        }
        curScreen = parentForCw;
        for (String om : new String[]{"openFresh", "method_31130"}) {
            try {
                Method m = cwCls.getDeclaredMethod(om, mcInstance.getClass(), screenCls);
                m.setAccessible(true);
                logS1("[Java] Trying to invoke: CreateWorldScreen." + om + " with args: [Minecraft, " + curScreen + "]");
                m.invoke(null, mcInstance, curScreen);
                return;
            } catch (NoSuchMethodException ignored) {}
        }
        for (Method m : cwCls.getDeclaredMethods()) {
            Class<?>[] pts = m.getParameterTypes();
            if (Modifier.isStatic(m.getModifiers()) && pts.length == 2 && pts[0].isInstance(mcInstance) && pts[1] == screenCls) {
                m.setAccessible(true);
                logS1("[MadnessUI] Invoking static CreateWorldScreen." + m.getName());
                m.invoke(null, mcInstance, curScreen);
                return;
            }
        }
        dumpMethods("CreateWorldScreen", cwCls);
        throw new NoSuchMethodException("No CreateWorldScreen.openFresh matched");
    }

    private static Object defaultPrimitive(Class<?> t) {
        if (t == boolean.class) return Boolean.FALSE;
        if (t == int.class) return Integer.valueOf(0);
        if (t == long.class) return Long.valueOf(0L);
        if (t == float.class) return Float.valueOf(0.0f);
        if (t == double.class) return Double.valueOf(0.0d);
        if (t == short.class) return Short.valueOf((short) 0);
        if (t == byte.class) return Byte.valueOf((byte) 0);
        if (t == char.class) return Character.valueOf('\0');
        return null;
    }

    private static void doJoinServer(String addr, Object curScreen) throws Throwable {
        logS1("[Java] joinServer called for: " + addr);
        Class<?> connectCls = findFirstClass(new String[]{"net.minecraft.client.gui.screens.ConnectScreen", "net.minecraft.class_412"});
        Class<?> serverAddrCls = findFirstClass(new String[]{"net.minecraft.client.multiplayer.resolver.ServerAddress", "net.minecraft.class_639"});
        Class<?> serverDataCls = findFirstClass(new String[]{"net.minecraft.client.multiplayer.ServerData", "net.minecraft.class_642"});
        if (connectCls == null || serverAddrCls == null || serverDataCls == null) {
            throw new ClassNotFoundException("ConnectScreen/ServerAddress/ServerData missing");
        }

        if (curScreen == null || curScreen.getClass().getName().endsWith("class_424")) {
            Class<?> tsCls = findFirstClass(new String[]{"net.minecraft.client.gui.screens.TitleScreen", "net.minecraft.class_442"});
            if (tsCls != null) {
                try { curScreen = tsCls.getConstructor().newInstance(); } catch (Throwable ignored) {}
            }
        }

        Object parsedAddr = null;
        for (String pm : new String[]{"parseString", "method_2950"}) {
            try {
                Method m = serverAddrCls.getDeclaredMethod(pm, String.class);
                m.setAccessible(true);
                parsedAddr = m.invoke(null, addr);
                if (parsedAddr != null) break;
            } catch (Throwable ignored) {}
        }
        if (parsedAddr == null) {
            for (Method m : serverAddrCls.getDeclaredMethods()) {
                if (Modifier.isStatic(m.getModifiers()) && m.getParameterCount() == 1 && m.getParameterTypes()[0] == String.class && m.getReturnType() == serverAddrCls) {
                    m.setAccessible(true);
                    parsedAddr = m.invoke(null, addr);
                    if (parsedAddr != null) break;
                }
            }
        }
        if (parsedAddr == null) {
            String host = addr;
            int port = 25565;
            int colon = addr.lastIndexOf(':');
            if (colon > 0 && colon < addr.length() - 1) {
                host = addr.substring(0, colon);
                try { port = Integer.parseInt(addr.substring(colon + 1)); } catch (Throwable ignored) {}
            }
            Constructor<?> c = serverAddrCls.getConstructor(String.class, int.class);
            c.setAccessible(true);
            parsedAddr = c.newInstance(host, port);
        }

        Object srvData = null;
        for (Constructor<?> c : serverDataCls.getConstructors()) {
            Class<?>[] pts = c.getParameterTypes();
            if (pts.length == 3 && pts[0] == String.class && pts[1] == String.class) {
                if (pts[2].isEnum()) {
                    Object[] ec = pts[2].getEnumConstants();
                    srvData = c.newInstance("Minecraft Server", addr, ec != null && ec.length > 0 ? ec[0] : null);
                    break;
                } else if (pts[2] == boolean.class) {
                    srvData = c.newInstance("Minecraft Server", addr, Boolean.FALSE);
                    break;
                }
            }
        }

        // Выбираем метод startConnecting с наименьшим числом аргументов (избегаем перегрузок с лишними int/Cookie)
        Method bestMethod = null;
        for (Method m : connectCls.getDeclaredMethods()) {
            Class<?>[] pts = m.getParameterTypes();
            if (Modifier.isStatic(m.getModifiers()) && pts.length >= 4 && pts[0] == screenCls && pts[1].isInstance(mcInstance) && pts[2] == serverAddrCls && pts[3] == serverDataCls) {
                if (bestMethod == null || pts.length < bestMethod.getParameterCount()) {
                    bestMethod = m;
                }
            }
        }

        if (bestMethod != null) {
            bestMethod.setAccessible(true);
            Class<?>[] pts = bestMethod.getParameterTypes();
            Object[] args = new Object[pts.length];
            args[0] = curScreen;
            args[1] = mcInstance;
            args[2] = parsedAddr;
            args[3] = srvData;
            for (int i = 4; i < pts.length; i++) {
                if (pts[i].isPrimitive()) args[i] = defaultPrimitive(pts[i]);
            }
            logS1("[Java] Invoking ConnectScreen." + bestMethod.getName() + " (" + pts.length + " args): " + Arrays.toString(args));
            bestMethod.invoke(null, args);
            return;
        }
        dumpMethods("ConnectScreen", connectCls);
        throw new NoSuchMethodException("No ConnectScreen.startConnecting matched");
    }

    public static void executeCommand(final String cmd) {
        if (cmd == null || cmd.isEmpty()) return;
        long now = System.currentTimeMillis();
        if (now - lastCmdMs < 600L) return;
        lastCmdMs = now;
        ensureInit();
        if (mcInstance == null) return;
        Runnable task = new Runnable() {
            public void run() {
                try {
                    Object cur = currentScreenField != null ? currentScreenField.get(mcInstance) : null;
                    if (cmd.startsWith("WORLD:")) doJoinWorld(cmd.substring(6));
                    else if (cmd.equals("CREATE_WORLD")) doCreateWorld(cur);
                    else if (cmd.startsWith("NEW_WORLD:")) doCreateNewWorld(cmd.substring(10), cur);
                    else if (cmd.startsWith("SERVER:")) doJoinServer(cmd.substring(7).trim(), cur);
                    else if (cmd.equals("RELOAD_OPTS")) {
                        Object opts = optionsField != null ? optionsField.get(mcInstance) : null;
                        if (opts != null) {
                            for (String lm : new String[]{"load", "method_1636"}) {
                                try { Method m = opts.getClass().getDeclaredMethod(lm); m.setAccessible(true); m.invoke(opts); break; } catch (Throwable ignored) {}
                            }
                        }
                    }
                } catch (Throwable t) {
                    worldLoadingStartMs = 0L;
                    logS1("[Java] Command error (" + cmd + "): " + t + " | cause=" + t.getCause());
                    t.printStackTrace();
                }
            }
        };
        try { if (executeMethod != null) executeMethod.invoke(mcInstance, task); else task.run(); } catch (Throwable t) { task.run(); }
    }

    public static void dispatch(final int action) {
        logS1("[Java] Dispatch called with action: " + action);
        ensureInit();
        if (mcInstance == null || setScreenMethod == null) return;
        Runnable task = new Runnable() {
            public void run() {
                try {
                    switch (action) {
                        case 4: if (stopMethod != null) stopMethod.invoke(mcInstance); break;
                        case 5: setScreenMethod.invoke(mcInstance, new Object[]{null}); break;
                        case 6: {
                            worldLoadingStartMs = 0L;
                            if (levelField != null && levelField.get(mcInstance) != null) {
                                for (String dm : new String[]{"disconnect", "method_18099", "method_18096"}) {
                                    try {
                                        Method m = mcInstance.getClass().getMethod(dm);
                                        m.setAccessible(true);
                                        m.invoke(mcInstance);
                                        break;
                                    } catch (Throwable ignored) {}
                                }
                            }
                            Class<?> c = findFirstClass(new String[]{"net.minecraft.client.gui.screens.TitleScreen", "net.minecraft.class_442"});
                            if (c != null) setScreenMethod.invoke(mcInstance, c.getConstructor().newInstance());
                            break;
                        }
                        case 7: {
                            Object cur = currentScreenField != null ? currentScreenField.get(mcInstance) : null;
                            if (cur != null) {
                                // Ищем BooleanConsumer (callback.accept(true)) в полях ConfirmScreen
                                for (Class<?> c = cur.getClass(); c != null; c = c.getSuperclass()) {
                                    for (Field f : c.getDeclaredFields()) {
                                        if (it.unimi.dsi.fastutil.booleans.BooleanConsumer.class.isAssignableFrom(f.getType())) {
                                            f.setAccessible(true);
                                            Object cb = f.get(cur);
                                            if (cb != null) {
                                                Method acc = cb.getClass().getMethod("accept", boolean.class);
                                                acc.setAccessible(true);
                                                acc.invoke(cb, true);
                                                break;
                                            }
                                        }
                                    }
                                }
                            }
                            break;
                        }
                        default: break;
                    }
                } catch (Throwable t) { logS1("[MadnessUI] Dispatch error: " + t); }
            }
        };
        try { if (executeMethod != null) executeMethod.invoke(mcInstance, task); else task.run(); } catch (Throwable t) { task.run(); }
    }
}

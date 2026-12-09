use egui_glow::glow::{self, HasContext};
use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jfloat, jint};
use jni::JNIEnv;
use std::ffi::CString;
use std::net::{TcpStream, ToSocketAddrs};
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

static ENGINE: Mutex<Option<IngameEngine>> = Mutex::new(None);

#[derive(Clone)]
struct ServerEntry {
    name: String,
    ip: String,
    ping_ms: Option<u32>,
}

#[derive(Clone)]
struct ModEntry {
    name: String,
    version: String,
    file_name: String,
    slug: String,
}

struct IngameEngine {
    gl: Arc<glow::Context>,
    ctx: egui::Context,
    painter: egui_glow::Painter,
    events: Vec<egui::Event>,
    last_mouse: egui::Pos2,
    pending_action: i32,
    pending_cmd: String,
    pack_name: String,
    player_name: String,
    game_dir: PathBuf,
    sub_page: u8,
    mp_tab: u8,
    settings_tab: u8,
    worlds: Vec<String>,
    selected_world: usize,
    new_world_name: String,
    new_world_mode: usize,
    new_world_diff: usize,
    new_world_cheats: bool,
    mods: Vec<ModEntry>,
    selected_mod: usize,
    mod_search: String,
    res_packs: Vec<String>,
    popular_servers: Vec<ServerEntry>,
    my_servers: Vec<ServerEntry>,
    selected_srv: usize,
    ip_input: String,
    srv_name_input: String,
    opt_fov: f32,
    opt_rd: i32,
    opt_fps: i32,
    opt_gamma: f32,
    opt_sound: f32,
    opt_music: f32,
    opt_sens: f32,
    opt_bobbing: bool,
    opt_autojump: bool,
    opt_shadows: bool,
    opt_particles: i32,
    opt_clouds: i32,
    theme_idx: usize,
    show_spheres: bool,
    show_grid: bool,
    orb_speed: f32,
    bg_particle_mode: usize,
    tab_anim_t: f32,
    hud_hp: f32,
    hud_max_hp: f32,
    hud_food: i32,
    hud_armor: i32,
    hud_xp_lvl: i32,
    hud_xp_prog: f32,
    hud_slot: usize,
    hud_hotbar: Vec<String>,
    fbo: Option<glow::NativeFramebuffer>,
    tex: Option<glow::NativeTexture>,
    fbo_size: (i32, i32),
}

struct GlStateGuard<'a> {
    gl: &'a glow::Context,
    prev_fbo: i32,
    prev_viewport: [i32; 4],
    prev_program: i32,
    prev_vao: i32,
    prev_vbo: i32,
    prev_ebo: i32,
    prev_tex: i32,
    prev_tex_2d: i32,
    blend: bool,
    depth: bool,
    cull: bool,
}

impl<'a> GlStateGuard<'a> {
    unsafe fn capture(gl: &'a glow::Context) -> Self {
        unsafe {
            let mut vp = [0i32; 4];
            gl.get_parameter_i32_slice(glow::VIEWPORT, &mut vp);
            Self {
                gl,
                prev_fbo: gl.get_parameter_i32(glow::FRAMEBUFFER_BINDING),
                prev_viewport: vp,
                prev_program: gl.get_parameter_i32(glow::CURRENT_PROGRAM),
                prev_vao: gl.get_parameter_i32(glow::VERTEX_ARRAY_BINDING),
                prev_vbo: gl.get_parameter_i32(glow::ARRAY_BUFFER_BINDING),
                prev_ebo: gl.get_parameter_i32(glow::ELEMENT_ARRAY_BUFFER_BINDING),
                prev_tex: gl.get_parameter_i32(glow::ACTIVE_TEXTURE),
                prev_tex_2d: gl.get_parameter_i32(glow::TEXTURE_BINDING_2D),
                blend: gl.is_enabled(glow::BLEND),
                depth: gl.is_enabled(glow::DEPTH_TEST),
                cull: gl.is_enabled(glow::CULL_FACE),
            }
        }
    }
}

impl Drop for GlStateGuard<'_> {
    fn drop(&mut self) {
        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, NonZeroU32::new(self.prev_fbo as u32).map(glow::NativeFramebuffer));
            self.gl.viewport(self.prev_viewport[0], self.prev_viewport[1], self.prev_viewport[2], self.prev_viewport[3]);
            self.gl.disable(glow::FRAMEBUFFER_SRGB);
            self.gl.disable(glow::SCISSOR_TEST);
            self.gl.color_mask(true, true, true, true);
            self.gl.active_texture(glow::TEXTURE0);
            self.gl.bind_texture(glow::TEXTURE_2D, NonZeroU32::new(self.prev_tex_2d as u32).map(glow::NativeTexture));
            self.gl.active_texture(self.prev_tex as u32);
            self.gl.use_program(NonZeroU32::new(self.prev_program as u32).map(glow::NativeProgram));
            self.gl.bind_vertex_array(NonZeroU32::new(self.prev_vao as u32).map(glow::NativeVertexArray));
            self.gl.bind_buffer(glow::ARRAY_BUFFER, NonZeroU32::new(self.prev_vbo as u32).map(glow::NativeBuffer));
            self.gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, NonZeroU32::new(self.prev_ebo as u32).map(glow::NativeBuffer));
            self.gl.blend_func_separate(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA, glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            self.gl.pixel_store_i32(glow::UNPACK_ROW_LENGTH, 0);
            if self.blend { self.gl.enable(glow::BLEND); } else { self.gl.disable(glow::BLEND); }
            if self.depth { self.gl.enable(glow::DEPTH_TEST); } else { self.gl.disable(glow::DEPTH_TEST); }
            if self.cull { self.gl.enable(glow::CULL_FACE); } else { self.gl.disable(glow::CULL_FACE); }
        }
    }
}

fn scan_worlds(gdir: &PathBuf) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(gdir.join("saves")) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() && p.join("level.dat").is_file() {
                if let Some(n) = p.file_name().and_then(|s| s.to_str()) { out.push(n.to_owned()); }
            }
        }
    }
    out.sort();
    out
}

fn scan_mods(gdir: &PathBuf) -> Vec<ModEntry> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(gdir.join("mods")) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) == Some("jar") {
                if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                    if stem.starts_with("madness-ui-bridge") { continue; }
                    let (mut name, mut ver) = (stem.to_owned(), "1.21.1".to_owned());
                    if let Some((left, right)) = stem.rsplit_once('-') {
                        if right.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                            name = left.to_owned();
                            ver = right.to_owned();
                        }
                    }
                    let slug = name.split('+').next().unwrap_or(&name).split('_').next().unwrap_or(&name).to_lowercase();
                    out.push(ModEntry { name, version: ver, file_name: format!("{}.jar", stem), slug });
                }
            }
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

fn scan_resource_packs(gdir: &PathBuf) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(gdir.join("resourcepacks")) {
        for e in rd.flatten() {
            if let Some(n) = e.file_name().to_str() { out.push(n.to_owned()); }
        }
    }
    out.sort();
    out
}

fn ping_server_tcp(addr: &str) -> Option<u32> {
    let host_port = if addr.contains(':') { addr.to_owned() } else { format!("{}:25565", addr) };
    let sock = host_port.to_socket_addrs().ok()?.next()?;
    let start = Instant::now();
    TcpStream::connect_timeout(&sock, Duration::from_millis(400)).ok()?;
    Some((start.elapsed().as_millis() as u32).max(1))
}

fn default_popular_servers() -> Vec<ServerEntry> {
    let list = [
        ("Hypixel Network", "mc.hypixel.net"),
        ("MineLand Network", "play.mineland.net"),
        ("FunTime", "mc.funtime.su"),
        ("ReallyWorld", "mc.reallyworld.ru"),
        ("HolyWorld", "mc.holyworld.ru"),
    ];
    list.iter().map(|(n, ip)| ServerEntry { name: (*n).to_owned(), ip: (*ip).to_owned(), ping_ms: None }).collect()
}

fn load_my_servers(gdir: &PathBuf) -> Vec<ServerEntry> {
    let mut out = Vec::new();
    if let Ok(txt) = std::fs::read_to_string(gdir.join("madness-servers.txt")) {
        for line in txt.lines() {
            if let Some((n, ip)) = line.split_once('|') {
                let ip_t = ip.trim();
                if !ip_t.is_empty() {
                    out.push(ServerEntry { name: n.trim().to_owned(), ip: ip_t.to_owned(), ping_ms: None });
                }
            }
        }
    }
    out
}

fn save_my_servers(gdir: &PathBuf, srvs: &[ServerEntry]) {
    let mut buf = String::new();
    for s in srvs { buf.push_str(&format!("{}|{}\n", s.name, s.ip)); }
    let _ = std::fs::write(gdir.join("madness-servers.txt"), buf);
}

fn read_options(gdir: &PathBuf) -> (f32, i32, i32, f32, f32, f32, f32, bool, bool, bool, i32, i32) {
    let (mut fov, mut rd, mut fps, mut gamma, mut sound, mut music, mut sens) = (70.0, 12, 120, 1.0, 1.0, 0.5, 0.5);
    let (mut bob, mut aj, mut shd, mut part, mut clouds) = (true, false, true, 0, 0);
    if let Ok(txt) = std::fs::read_to_string(gdir.join("options.txt")) {
        for line in txt.lines() {
            if let Some(v) = line.strip_prefix("fov:") { if let Ok(f) = v.trim().parse::<f32>() { fov = (f * 40.0 + 70.0).clamp(30.0, 110.0); } }
            else if let Some(v) = line.strip_prefix("renderDistance:") { if let Ok(i) = v.trim().parse::<i32>() { rd = i.clamp(2, 32); } }
            else if let Some(v) = line.strip_prefix("maxFps:") { if let Ok(i) = v.trim().parse::<i32>() { fps = i.clamp(30, 260); } }
            else if let Some(v) = line.strip_prefix("gamma:") { if let Ok(f) = v.trim().parse::<f32>() { gamma = f.clamp(0.0, 1.0); } }
            else if let Some(v) = line.strip_prefix("soundCategory_master:") { if let Ok(f) = v.trim().parse::<f32>() { sound = f.clamp(0.0, 1.0); } }
            else if let Some(v) = line.strip_prefix("soundCategory_music:") { if let Ok(f) = v.trim().parse::<f32>() { music = f.clamp(0.0, 1.0); } }
            else if let Some(v) = line.strip_prefix("mouseSensitivity:") { if let Ok(f) = v.trim().parse::<f32>() { sens = f.clamp(0.0, 1.0); } }
            else if let Some(v) = line.strip_prefix("bobView:") { bob = v.trim() == "true"; }
            else if let Some(v) = line.strip_prefix("autoJump:") { aj = v.trim() == "true"; }
            else if let Some(v) = line.strip_prefix("entityShadows:") { shd = v.trim() == "true"; }
            else if let Some(v) = line.strip_prefix("particles:") { if let Ok(i) = v.trim().parse::<i32>() { part = i.clamp(0, 2); } }
            else if let Some(v) = line.strip_prefix("renderClouds:") {
                let t = v.trim().trim_matches('"');
                clouds = if t == "fast" { 1 } else if t == "false" { 2 } else { 0 };
            }
        }
    }
    (fov, rd, fps, gamma, sound, music, sens, bob, aj, shd, part, clouds)
}

fn save_options(gdir: &PathBuf, fov: f32, rd: i32, fps: i32, gamma: f32, sound: f32, music: f32, sens: f32, bob: bool, aj: bool, shd: bool, part: i32, clouds: i32) {
    let p = gdir.join("options.txt");
    let raw = std::fs::read_to_string(&p).unwrap_or_default();
    let fov_norm = ((fov - 70.0) / 40.0).clamp(-1.0, 1.0);
    let cl_str = match clouds { 1 => "\"fast\"", 2 => "\"false\"", _ => "\"true\"" };
    let mut lines: Vec<String> = raw.lines().map(|s| s.to_owned()).collect();
    let updates = [
        ("fov:", format!("fov:{:.2}", fov_norm)),
        ("renderDistance:", format!("renderDistance:{}", rd)),
        ("maxFps:", format!("maxFps:{}", fps)),
        ("gamma:", format!("gamma:{:.2}", gamma)),
        ("soundCategory_master:", format!("soundCategory_master:{:.2}", sound)),
        ("soundCategory_music:", format!("soundCategory_music:{:.2}", music)),
        ("mouseSensitivity:", format!("mouseSensitivity:{:.2}", sens)),
        ("bobView:", format!("bobView:{}", bob)),
        ("autoJump:", format!("autoJump:{}", aj)),
        ("entityShadows:", format!("entityShadows:{}", shd)),
        ("particles:", format!("particles:{}", part)),
        ("renderClouds:", format!("renderClouds:{}", cl_str)),
    ];
    for (prefix, val) in updates {
        if let Some(slot) = lines.iter_mut().find(|l| l.starts_with(prefix)) { *slot = val; }
        else { lines.push(val); }
    }
    let _ = std::fs::write(p, lines.join("\n") + "\n");
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_e3chant1x_madnessui_MadnessNative_init(mut env: JNIEnv, _cls: JClass, pack: JString, player: JString, gdir: JString) {
    let pack_name: String = env.get_string(&pack).map(|s| s.into()).unwrap_or_else(|_| "Madness Pack".into());
    let player_name: String = env.get_string(&player).map(|s| s.into()).unwrap_or_else(|_| "Player".into());
    let gd_str: String = env.get_string(&gdir).map(|s| s.into()).unwrap_or_else(|_| ".".into());
    let game_dir = PathBuf::from(gd_str);

    unsafe extern "C" {
        fn dlopen(filename: *const std::ffi::c_char, flags: i32) -> *mut std::ffi::c_void;
        fn dlsym(handle: *mut std::ffi::c_void, symbol: *const std::ffi::c_char) -> *mut std::ffi::c_void;
    }
    let gl = unsafe {
        let libgl = dlopen(CString::new("libGL.so.1").unwrap().as_ptr(), 0x101);
        Arc::new(glow::Context::from_loader_function(|s| {
            let cs = CString::new(s).unwrap();
            let mut ptr = if !libgl.is_null() { dlsym(libgl, cs.as_ptr()) } else { std::ptr::null_mut() };
            if ptr.is_null() { ptr = dlsym(std::ptr::null_mut(), cs.as_ptr()); }
            if ptr.is_null() && !libgl.is_null() {
                type GetProc = unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_void;
                let fn_ptr = dlsym(libgl, CString::new("glXGetProcAddressARB").unwrap().as_ptr());
                if !fn_ptr.is_null() { let gp: GetProc = std::mem::transmute(fn_ptr); ptr = gp(cs.as_ptr()); }
            }
            ptr as *const _
        }))
    };

    let ctx = egui::Context::default();
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert("madness_jb".to_owned(), Arc::new(egui::FontData::from_static(include_bytes!("../../../assets/JetBrainsMono-Regular.ttf"))));
    fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "madness_jb".to_owned());
    fonts.families.entry(egui::FontFamily::Monospace).or_default().insert(0, "madness_jb".to_owned());
    ctx.set_fonts(fonts);
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    ctx.set_style(style);

    let painter = match egui_glow::Painter::new(Arc::clone(&gl), "", None, false) {
        Ok(p) => p,
        Err(e) => { eprintln!("[MadnessUI] Painter init error: {e}"); return; }
    };

    let worlds = scan_worlds(&game_dir);
    let mods = scan_mods(&game_dir);
    let res_packs = scan_resource_packs(&game_dir);
    let popular_servers = default_popular_servers();
    let my_servers = load_my_servers(&game_dir);
    let (opt_fov, opt_rd, opt_fps, opt_gamma, opt_sound, opt_music, opt_sens, opt_bobbing, opt_autojump, opt_shadows, opt_particles, opt_clouds) = read_options(&game_dir);

    if let Ok(mut guard) = ENGINE.lock() {
        *guard = Some(IngameEngine {
            gl, ctx, painter, events: Vec::new(), last_mouse: egui::Pos2::ZERO,
            pending_action: 0, pending_cmd: String::new(), pack_name, player_name, game_dir,
            sub_page: 0, mp_tab: 0, settings_tab: 0,
            worlds, selected_world: 0, new_world_name: "Новый мир".to_owned(), new_world_mode: 0, new_world_diff: 2, new_world_cheats: false,
            mods, selected_mod: 0, mod_search: String::new(), res_packs,
            popular_servers, my_servers, selected_srv: 0, ip_input: String::new(), srv_name_input: "Мой сервер".to_owned(),
            opt_fov, opt_rd, opt_fps, opt_gamma, opt_sound, opt_music, opt_sens, opt_bobbing, opt_autojump, opt_shadows, opt_particles, opt_clouds,
            theme_idx: 0, show_spheres: true, show_grid: true, orb_speed: 1.0, bg_particle_mode: 1, tab_anim_t: 1.0,
            hud_hp: 20.0, hud_max_hp: 20.0, hud_food: 20, hud_armor: 0, hud_xp_lvl: 0, hud_xp_prog: 0.0, hud_slot: 0, hud_hotbar: vec![String::new(); 9],
            fbo: None, tex: None, fbo_size: (0, 0),
        });
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_e3chant1x_madnessui_MadnessNative_onMouseMove(_env: JNIEnv, _cls: JClass, x: jfloat, y: jfloat) {
    if let Ok(mut g) = ENGINE.lock() {
        if let Some(e) = g.as_mut() { e.last_mouse = egui::pos2(x, y); e.events.push(egui::Event::PointerMoved(e.last_mouse)); }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_e3chant1x_madnessui_MadnessNative_onMouseButton(_env: JNIEnv, _cls: JClass, btn: jint, pressed: jboolean) {
    if let Ok(mut g) = ENGINE.lock() {
        if let Some(e) = g.as_mut() {
            let b = match btn { 1 => egui::PointerButton::Secondary, 2 => egui::PointerButton::Middle, _ => egui::PointerButton::Primary };
            e.events.push(egui::Event::PointerButton { pos: e.last_mouse, button: b, pressed: pressed != 0, modifiers: egui::Modifiers::NONE });
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_e3chant1x_madnessui_MadnessNative_onCharInput(_env: JNIEnv, _cls: JClass, cp: jint) {
    if let (Ok(mut g), Some(ch)) = (ENGINE.lock(), char::from_u32(cp as u32)) {
        if let Some(e) = g.as_mut() {
            if !ch.is_control() { e.events.push(egui::Event::Text(ch.to_string())); }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_e3chant1x_madnessui_MadnessNative_onKeySpecial(_env: JNIEnv, _cls: JClass, key: jint, pressed: jboolean) {
    if let Ok(mut g) = ENGINE.lock() {
        if let Some(e) = g.as_mut() {
            let k = match key { 259 => Some(egui::Key::Backspace), 261 => Some(egui::Key::Delete), 257 => Some(egui::Key::Enter), _ => None };
            if let Some(ek) = k {
                e.events.push(egui::Event::Key { key: ek, physical_key: Some(ek), pressed: pressed != 0, repeat: false, modifiers: egui::Modifiers::NONE });
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_e3chant1x_madnessui_MadnessNative_updateHudState(
    mut env: JNIEnv, _cls: JClass, hp: jfloat, max_hp: jfloat, food: jint, armor: jint, xp_lvl: jint, xp_prog: jfloat, slot: jint, hotbar: JString,
) {
    let hb_str: String = env.get_string(&hotbar).map(|s| s.into()).unwrap_or_default();
    if let Ok(mut g) = ENGINE.lock() {
        if let Some(e) = g.as_mut() {
            e.hud_hp = hp.max(0.0);
            e.hud_max_hp = max_hp.max(1.0);
            e.hud_food = food.clamp(0, 20);
            e.hud_armor = armor.clamp(0, 20);
            e.hud_xp_lvl = xp_lvl.max(0);
            e.hud_xp_prog = xp_prog.clamp(0.0, 1.0);
            e.hud_slot = (slot.clamp(0, 8)) as usize;
            let mut items: Vec<String> = hb_str.split('|').map(|s| s.to_owned()).collect();
            items.resize(9, String::new());
            e.hud_hotbar = items;
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_e3chant1x_madnessui_MadnessNative_pollCommand<'local>(env: JNIEnv<'local>, _cls: JClass<'local>) -> JString<'local> {
    let cmd = if let Ok(mut g) = ENGINE.lock() { g.as_mut().map(|e| std::mem::take(&mut e.pending_cmd)).unwrap_or_default() } else { String::new() };
    env.new_string(cmd).unwrap_or_else(|_| env.new_string("").unwrap())
}

fn draw_gradient_orb(p: &egui::Painter, center: egui::Pos2, radius: f32, rgb: (u8, u8, u8), alpha: u8) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, egui::Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, alpha));
    let edge_col = egui::Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, 0);
    for i in 0..=36u32 {
        let a = (i as f32 / 36.0) * std::f32::consts::TAU;
        mesh.colored_vertex(egui::pos2(center.x + a.cos() * radius, center.y + a.sin() * radius), edge_col);
    }
    for i in 1..=36u32 { mesh.add_triangle(0, i, i + 1); }
    p.add(egui::Shape::mesh(mesh));
}

fn glass_card(p: &egui::Painter, rect: egui::Rect, rounding: f32, hovered: bool, selected: bool, accent: egui::Color32) {
    let bg = if selected {
        egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 34)
    } else if hovered {
        egui::Color32::from_rgba_unmultiplied(28, 35, 48, 215)
    } else {
        egui::Color32::from_rgba_unmultiplied(20, 25, 35, 195)
    };
    let stroke = if selected {
        egui::Stroke::new(1.5_f32, accent)
    } else if hovered {
        egui::Stroke::new(1.2_f32, egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 150))
    } else {
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(46, 56, 74, 175))
    };
    p.rect_filled(rect, rounding, bg);
    p.rect_stroke(rect, rounding, stroke, egui::StrokeKind::Inside);
}

fn mc_btn(ui: &mut egui::Ui, size: egui::Vec2, text: &str, accent: egui::Color32, primary: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let hov = resp.hovered();
    let act = resp.is_pointer_button_down_on();
    let draw_rect = if act { rect.shrink(1.5) } else { rect };
    let p = ui.painter();
    if primary {
        let bg = if act {
            egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 190)
        } else if hov {
            egui::Color32::from_rgb(accent.r().saturating_add(18), accent.g().saturating_add(18), accent.b().saturating_add(18))
        } else {
            accent
        };
        if hov {
            p.rect_filled(draw_rect.expand(2.5), 10.0, egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 40));
        }
        p.rect_filled(draw_rect, 8.0, bg);
        p.text(draw_rect.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(13.5), egui::Color32::from_rgb(10, 14, 20));
    } else {
        glass_card(p, draw_rect, 8.0, hov, false, accent);
        p.text(draw_rect.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(13.0), egui::Color32::from_rgb(230, 236, 245));
    }
    resp.clicked()
}

fn sidebar_item(ui: &mut egui::Ui, width: f32, label: &str, active: bool, accent: egui::Color32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 36.0), egui::Sense::click());
    let hov = resp.hovered();
    let p = ui.painter();
    if active {
        p.rect_filled(rect, 8.0, accent);
        p.text(egui::pos2(rect.left() + 14.0, rect.center().y), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(13.5), egui::Color32::from_rgb(10, 14, 20));
    } else {
        if hov {
            p.rect_filled(rect, 8.0, egui::Color32::from_rgba_unmultiplied(30, 38, 52, 180));
        }
        p.text(egui::pos2(rect.left() + 14.0, rect.center().y), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(13.5), if hov { egui::Color32::WHITE } else { egui::Color32::from_rgb(185, 196, 214) });
    }
    resp.clicked()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_e3chant1x_madnessui_MadnessNative_renderFrame(_env: JNIEnv, _cls: JClass, width: jint, height: jint, scale: jfloat, screen_mode: jint) -> jint {
    if screen_mode == 5 { return 0; }
    let mut guard = match ENGINE.lock() { Ok(g) => g, Err(_) => return 0 };
    let eng = match guard.as_mut() { Some(e) => e, None => return 0 };
    eng.pending_action = 0;

    let ppp = scale.max(1.0);
    let raw_input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width as f32 / ppp, height as f32 / ppp))),
        events: std::mem::take(&mut eng.events),
        ..Default::default()
    };

    let themes: [(&str, (u8, u8, u8)); 5] = [
        ("Изумруд (Стандарт)", (27, 217, 106)),
        ("Кибер-голубой", (56, 189, 248)),
        ("Неоновый аметист", (168, 85, 247)),
        ("Закатный янтарь", (245, 158, 11)),
        ("Алый неон", (244, 63, 94)),
    ];
    let (theme_name, ac_rgb) = themes[eng.theme_idx % themes.len()];
    let neon = egui::Color32::from_rgb(ac_rgb.0, ac_rgb.1, ac_rgb.2);
    eng.tab_anim_t = (eng.tab_anim_t + 0.08).min(1.0);

    let full_output = eng.ctx.run(raw_input, |ctx| {
        let t = ctx.input(|i| i.time) as f32;
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| {
            let rect = ui.max_rect();
            let p = ui.painter();
            if screen_mode == 0 {
                // ПРОЗРАЧНЫЙ HUD В МИРЕ В СТИЛЕ MADNESS LAUNCHER v2.0
                let (cx, cy) = (rect.center().x, rect.center().y);
                p.line_segment([egui::pos2(cx - 6.0, cy), egui::pos2(cx + 6.0, cy)], egui::Stroke::new(1.5_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 200)));
                p.line_segment([egui::pos2(cx, cy - 6.0), egui::pos2(cx, cy + 6.0)], egui::Stroke::new(1.5_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 200)));

                // Верхний левый бейдж клиента (полупрозрачное стекло)
                let top_pill = egui::Rect::from_min_size(egui::pos2(14.0, 14.0), egui::vec2(230.0, 28.0));
                glass_card(p, top_pill, 8.0, false, false, neon);
                p.text(egui::pos2(top_pill.left() + 12.0, top_pill.center().y), egui::Align2::LEFT_CENTER, format!("MADNESS  •  {}", eng.player_name), egui::FontId::monospace(11.5), neon);

                // Нижний просторный стеклянный хотбар (9 слотов)
                let (slot_sz, slot_gap) = (44.0_f32, 6.0_f32);
                let hb_w = slot_sz * 9.0 + slot_gap * 8.0;
                let hb_x = cx - hb_w * 0.5;
                let hb_y = rect.bottom() - slot_sz - 14.0;

                // Полоска опыта (XP) над хотбаром
                let xp_y = hb_y - 11.0;
                let xp_bg = egui::Rect::from_min_size(egui::pos2(hb_x, xp_y), egui::vec2(hb_w, 5.0));
                p.rect_filled(xp_bg, 2.5, egui::Color32::from_rgba_unmultiplied(15, 20, 28, 175));
                if eng.hud_xp_prog > 0.01 {
                    p.rect_filled(egui::Rect::from_min_size(egui::pos2(hb_x, xp_y), egui::vec2(hb_w * eng.hud_xp_prog, 5.0)), 2.5, neon);
                }
                if eng.hud_xp_lvl > 0 {
                    p.text(egui::pos2(cx, xp_y - 3.0), egui::Align2::CENTER_BOTTOM, format!("LVL {}", eng.hud_xp_lvl), egui::FontId::monospace(11.5), neon);
                }

                // Стеклянные плашки HP / Брони и Сытости над опытом
                let bar_w = (hb_w - 44.0) * 0.5;
                let bar_y = xp_y - 22.0;
                let hp_r = egui::Rect::from_min_size(egui::pos2(hb_x, bar_y), egui::vec2(bar_w, 16.0));
                glass_card(p, hp_r, 6.0, false, false, egui::Color32::from_rgb(244, 63, 94));
                let hp_f = (eng.hud_hp / eng.hud_max_hp).clamp(0.0, 1.0);
                p.rect_filled(egui::Rect::from_min_size(egui::pos2(hb_x + 2.0, bar_y + 2.0), egui::vec2((bar_w - 4.0) * hp_f, 12.0)), 4.0, egui::Color32::from_rgba_unmultiplied(244, 63, 94, 195));
                p.text(hp_r.center(), egui::Align2::CENTER_CENTER, format!("❤ {:.0} / {:.0}", eng.hud_hp, eng.hud_max_hp), egui::FontId::monospace(10.5), egui::Color32::WHITE);

                let fd_x = hb_x + hb_w - bar_w;
                let fd_r = egui::Rect::from_min_size(egui::pos2(fd_x, bar_y), egui::vec2(bar_w, 16.0));
                glass_card(p, fd_r, 6.0, false, false, egui::Color32::from_rgb(245, 158, 11));
                let fd_f = (eng.hud_food as f32 / 20.0).clamp(0.0, 1.0);
                p.rect_filled(egui::Rect::from_min_size(egui::pos2(fd_x + 2.0 + (bar_w - 4.0) * (1.0 - fd_f), bar_y + 2.0), egui::vec2((bar_w - 4.0) * fd_f, 12.0)), 4.0, egui::Color32::from_rgba_unmultiplied(245, 158, 11, 195));
                p.text(fd_r.center(), egui::Align2::CENTER_CENTER, format!("🍖 {} / 20", eng.hud_food), egui::FontId::monospace(10.5), egui::Color32::WHITE);

                if eng.hud_armor > 0 {
                    let ar_r = egui::Rect::from_min_size(egui::pos2(hb_x, bar_y - 20.0), egui::vec2(bar_w * 0.65, 15.0));
                    glass_card(p, ar_r, 5.0, false, false, egui::Color32::from_rgb(56, 189, 248));
                    p.text(ar_r.center(), egui::Align2::CENTER_CENTER, format!("🛡 Броня: {}", eng.hud_armor), egui::FontId::monospace(10.0), egui::Color32::from_rgb(185, 230, 255));
                }

                for i in 0..9 {
                    let sx = hb_x + i as f32 * (slot_sz + slot_gap);
                    let sr = egui::Rect::from_min_size(egui::pos2(sx, hb_y), egui::vec2(slot_sz, slot_sz));
                    let sel = i == eng.hud_slot;
                    glass_card(p, sr, 9.0, false, sel, neon);
                    p.text(egui::pos2(sr.left() + 5.0, sr.top() + 3.0), egui::Align2::LEFT_TOP, format!("{}", i + 1), egui::FontId::monospace(9.5), if sel { neon } else { egui::Color32::from_rgb(130, 145, 165) });
                    if let Some(lbl) = eng.hud_hotbar.get(i) {
                        if !lbl.is_empty() {
                            p.text(sr.center(), egui::Align2::CENTER_CENTER, lbl, egui::FontId::proportional(9.0), egui::Color32::WHITE);
                        }
                    }
                }
                return;
            }

            let sb_w = 216.0_f32;
            let top_h = 46.0_f32;
            p.rect_filled(rect, 0.0, egui::Color32::from_rgb(13, 16, 23));

            if eng.show_spheres {
                let spd = eng.orb_speed;
                let orbs: [(f32, f32, f32, (u8, u8, u8), u8, f32, f32); 6] = [
                    (0.28, 0.25, 220.0, ac_rgb, 30, 0.35, 0.25),
                    (0.82, 0.28, 240.0, (55, 135, 255), 26, -0.28, 0.30),
                    (0.54, 0.78, 250.0, (145, 75, 255), 22, 0.22, -0.25),
                    (0.30, 0.74, 180.0, (40, 210, 195), 20, -0.32, -0.22),
                    (0.76, 0.72, 190.0, ac_rgb, 22, 0.30, 0.20),
                    (0.52, 0.20, 170.0, (90, 165, 255), 20, -0.20, -0.30),
                ];
                for (i, (bx, by, r, col, a, vx, vy)) in orbs.iter().enumerate() {
                    let ph = i as f32 * 1.15;
                    let cx = rect.width() * (bx + 0.045 * (t * spd * vx + ph).sin());
                    let cy = rect.height() * (by + 0.045 * (t * spd * vy + ph).cos());
                    draw_gradient_orb(p, egui::pos2(cx, cy), *r, *col, *a);
                }
            }

            if eng.show_grid {
                let max_x = rect.right().min(8192.0);
                let max_y = rect.bottom().min(8192.0);
                let mut x = 0.0;
                while x < max_x { p.line_segment([egui::pos2(x, 0.0), egui::pos2(x, max_y)], egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 5))); x += 38.0; }
                let mut y = 0.0;
                while y < max_y { p.line_segment([egui::pos2(0.0, y), egui::pos2(max_x, y)], egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 5))); y += 38.0; }
            }

            // Фон левого сайдбара (0..216px сверху до низа) и верхней шапки
            let sb_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(sb_w, rect.height()));
            p.rect_filled(sb_rect, 0.0, egui::Color32::from_rgba_unmultiplied(12, 16, 23, 238));
            p.line_segment([egui::pos2(sb_w, 0.0), egui::pos2(sb_w, rect.height())], egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(44, 54, 72, 195)));

            let top_rect = egui::Rect::from_min_size(egui::pos2(sb_w, 0.0), egui::vec2((rect.width() - sb_w).max(100.0), top_h));
            p.rect_filled(top_rect, 0.0, egui::Color32::from_rgba_unmultiplied(14, 18, 26, 215));
            p.line_segment([egui::pos2(sb_w, top_h), egui::pos2(rect.right(), top_h)], egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(44, 54, 72, 180)));
            p.text(egui::pos2(sb_w + 22.0, top_h * 0.5), egui::Align2::LEFT_CENTER, format!("Сборка: {}", eng.pack_name), egui::FontId::proportional(13.0), egui::Color32::from_rgb(200, 210, 225));
            p.text(egui::pos2(rect.right() - 22.0, top_h * 0.5), egui::Align2::RIGHT_CENTER, format!("{}  |  Fabric 1.21.1", eng.player_name), egui::FontId::monospace(12.0), neon);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                ui.vertical(|ui| {
                    ui.set_width(sb_w);
                    ui.set_min_height(rect.height());
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        ui.vertical(|ui| {
                            ui.set_width(sb_w - 24.0);
                    ui.label(egui::RichText::new("MADNESS CLIENT").size(15.5).strong().color(neon));
                    ui.label(egui::RichText::new(if screen_mode == 2 { "ИГРОВОЕ МЕНЮ" } else { "NATIVE RUST UI v2.0" }).size(10.5).monospace().color(egui::Color32::from_rgb(135, 150, 175)));
                    ui.add_space(16.0);

                    let item_w = sb_w - 24.0;
                    if screen_mode == 1 {
                        if sidebar_item(ui, item_w, "▶  Главная", eng.sub_page == 0, neon) { eng.sub_page = 0; eng.tab_anim_t = 0.0; }
                        ui.add_space(4.0);
                        if sidebar_item(ui, item_w, "🌍  Одиночная игра", eng.sub_page == 1 || eng.sub_page == 8, neon) { eng.worlds = scan_worlds(&eng.game_dir); eng.sub_page = 1; eng.tab_anim_t = 0.0; }
                        ui.add_space(4.0);
                        if sidebar_item(ui, item_w, "🌐  Сетевая игра", eng.sub_page == 2, neon) { eng.popular_servers = default_popular_servers(); eng.my_servers = load_my_servers(&eng.game_dir); eng.sub_page = 2; eng.tab_anim_t = 0.0; }
                        ui.add_space(4.0);
                        if sidebar_item(ui, item_w, "📦  Моды", eng.sub_page == 4, neon) { eng.mods = scan_mods(&eng.game_dir); eng.sub_page = 4; eng.tab_anim_t = 0.0; }
                        ui.add_space(4.0);
                        if sidebar_item(ui, item_w, "⚙  Настройки", eng.sub_page == 3, neon) {
                            let (f, r, fps, g, s, mu, sn, b, aj, sh, pt, cl) = read_options(&eng.game_dir);
                            eng.opt_fov = f; eng.opt_rd = r; eng.opt_fps = fps; eng.opt_gamma = g; eng.opt_sound = s; eng.opt_music = mu; eng.opt_sens = sn; eng.opt_bobbing = b; eng.opt_autojump = aj; eng.opt_shadows = sh; eng.opt_particles = pt; eng.opt_clouds = cl;
                            eng.res_packs = scan_resource_packs(&eng.game_dir);
                            eng.sub_page = 3; eng.tab_anim_t = 0.0;
                        }
                        ui.add_space(4.0);
                        if sidebar_item(ui, item_w, "🎨  Кастомизация", eng.sub_page == 5, neon) { eng.sub_page = 5; eng.tab_anim_t = 0.0; }
                    } else {
                        if sidebar_item(ui, item_w, "▶  Пауза", eng.sub_page == 0, neon) { eng.sub_page = 0; }
                        ui.add_space(4.0);
                        if sidebar_item(ui, item_w, "⚙  Настройки", eng.sub_page == 3, neon) { eng.sub_page = 3; }
                        ui.add_space(4.0);
                        if sidebar_item(ui, item_w, "🎨  Кастомизация", eng.sub_page == 5, neon) { eng.sub_page = 5; }
                    }

                    // Нижний блок профиля и главная кнопка запуска (как на скриншоте лаунчера)
                    let rem = (ctx.screen_rect().height() - 345.0).max(12.0);
                    ui.add_space(rem);
                    let prof_r = ui.allocate_exact_size(egui::vec2(item_w, 46.0), egui::Sense::hover()).0;
                    glass_card(ui.painter(), prof_r, 8.0, false, false, neon);
                    ui.painter().text(egui::pos2(prof_r.left() + 12.0, prof_r.top() + 14.0), egui::Align2::LEFT_CENTER, "● В сети (Madness)", egui::FontId::monospace(10.0), neon);
                    ui.painter().text(egui::pos2(prof_r.left() + 12.0, prof_r.top() + 31.0), egui::Align2::LEFT_CENTER, &eng.player_name, egui::FontId::proportional(13.0), egui::Color32::WHITE);
                    ui.add_space(8.0);
                    if screen_mode == 1 {
                        if mc_btn(ui, egui::vec2(item_w, 38.0), "▶  ИГРАТЬ", neon, true) {
                            eng.worlds = scan_worlds(&eng.game_dir);
                            if let Some(w) = eng.worlds.first() { eng.pending_cmd = format!("WORLD:{}", w); } else { eng.sub_page = 8; }
                        }
                        ui.add_space(6.0);
                        if mc_btn(ui, egui::vec2(item_w, 28.0), "Выйти из игры", egui::Color32::from_rgb(240, 85, 85), false) { eng.pending_action = 4; }
                    } else {
                        if mc_btn(ui, egui::vec2(item_w, 38.0), "▶  ВЕРНУТЬСЯ", neon, true) { eng.pending_action = 5; }
                        ui.add_space(6.0);
                        if mc_btn(ui, egui::vec2(item_w, 28.0), "В главное меню", egui::Color32::from_rgb(240, 85, 85), false) { eng.pending_action = 6; }
                    }
                        });
                    });
                });

                let slide_offset = (1.0 - eng.tab_anim_t) * 18.0;
                let content_rect = egui::Rect::from_min_max(
                    egui::pos2(sb_w + 26.0 + slide_offset, top_h + 22.0),
                    egui::pos2(rect.right() - 26.0, rect.bottom() - 22.0),
                );
                let cw = content_rect.width().max(320.0);

                ui.vertical(|ui| {
                    ui.set_width((rect.width() - sb_w).max(360.0));
                    ui.set_min_height(rect.height());
                ui.add_space(top_h + 22.0);
                ui.horizontal(|ui| {
                    ui.add_space(26.0 + slide_offset);
                    ui.vertical(|ui| {
                        ui.set_width(cw);
                ui.vertical(|ui| {
                    if screen_mode == 6 {
                        let warn_r = ui.allocate_exact_size(egui::vec2(cw, 165.0), egui::Sense::hover()).0;
                        glass_card(ui.painter(), warn_r, 12.0, false, true, egui::Color32::from_rgb(245, 158, 11));
                        ui.painter().text(egui::pos2(warn_r.left() + 24.0, warn_r.top() + 34.0), egui::Align2::LEFT_CENTER, "⚠  ПОДТВЕРЖДЕНИЕ ЗАГРУЗКИ МИРА", egui::FontId::proportional(19.0), egui::Color32::from_rgb(245, 158, 11));
                        ui.painter().text(egui::pos2(warn_r.left() + 24.0, warn_r.top() + 68.0), egui::Align2::LEFT_CENTER, "Мир использует экспериментальные функции или контент-моды сборки.", egui::FontId::proportional(13.0), egui::Color32::from_rgb(200, 212, 230));
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 12.0;
                            if mc_btn(ui, egui::vec2(230.0, 38.0), "✔  Я знаю, что делаю (Войти)", neon, true) {
                                eng.pending_action = 7;
                            }
                            if mc_btn(ui, egui::vec2(170.0, 38.0), "✖  Отмена", egui::Color32::from_rgb(240, 85, 85), false) {
                                eng.pending_action = 6;
                            }
                        });
                    } else if screen_mode == 3 || screen_mode >= 400 {
                        let is_world = screen_mode >= 400;
                        let pct = if is_world { (screen_mode - 400).clamp(0, 100) } else { 0 };
                        let load_r = ui.allocate_exact_size(egui::vec2(cw, 150.0), egui::Sense::hover()).0;
                        glass_card(ui.painter(), load_r, 12.0, false, true, neon);
                        let title = if is_world {
                            if pct > 0 { format!("ГЕНЕРАЦИЯ МИРА... {}%", pct) } else { "ПОДГОТОВКА СЕРВЕРА И ДАТАПАКОВ...".to_owned() }
                        } else {
                            "ЗАГРУЗКА СБОРКИ MINECRAFT...".to_owned()
                        };
                        ui.painter().text(egui::pos2(load_r.left() + 24.0, load_r.top() + 34.0), egui::Align2::LEFT_CENTER, title, egui::FontId::proportional(20.0), egui::Color32::WHITE);
                        ui.painter().text(egui::pos2(load_r.left() + 24.0, load_r.top() + 64.0), egui::Align2::LEFT_CENTER, "Инициализация чанков, датапаков и модов Fabric 1.21.1", egui::FontId::proportional(13.0), egui::Color32::from_rgb(175, 190, 210));
                        let bar_bg = egui::Rect::from_min_size(egui::pos2(load_r.left() + 24.0, load_r.top() + 92.0), egui::vec2((cw - 48.0).max(120.0), 12.0));
                        ui.painter().rect_filled(bar_bg, 6.0, egui::Color32::from_rgb(20, 26, 38));
                        let fill_frac = if pct > 0 { pct as f32 / 100.0 } else { ((t * 0.7).sin() * 0.5 + 0.5) * 0.35 + 0.1 };
                        ui.painter().rect_filled(egui::Rect::from_min_size(bar_bg.min, egui::vec2(bar_bg.width() * fill_frac, 12.0)), 6.0, neon);
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.add_space(16.0);
                            if mc_btn(ui, egui::vec2(190.0, 34.0), "✖  Отмена / В меню", egui::Color32::from_rgb(240, 85, 85), false) {
                                eng.pending_action = 6;
                            }
                        });
                    } else if screen_mode == 2 && eng.sub_page == 0 {
                        ui.label(egui::RichText::new("ИГРА НА ПАУЗЕ").size(22.0).strong().color(egui::Color32::WHITE));
                        ui.add_space(12.0);
                        if mc_btn(ui, egui::vec2(280.0, 40.0), "▶  Вернуться к игре", neon, true) { eng.pending_action = 5; }
                        ui.add_space(10.0);
                        if mc_btn(ui, egui::vec2(280.0, 38.0), "⚙  Настройки", neon, false) { eng.sub_page = 3; }
                        ui.add_space(10.0);
                        if mc_btn(ui, egui::vec2(280.0, 38.0), "🎨  Кастомизация HUD и UI", neon, false) { eng.sub_page = 5; }
                        ui.add_space(10.0);
                        if mc_btn(ui, egui::vec2(280.0, 38.0), "Сохранить и выйти в меню", egui::Color32::from_rgb(240, 85, 85), false) { eng.pending_action = 6; }
                    } else if eng.sub_page == 0 {
                        // Главная страница (как в Madness Launcher v2.0)
                        let hero_r = ui.allocate_exact_size(egui::vec2(cw, 118.0), egui::Sense::hover()).0;
                        glass_card(ui.painter(), hero_r, 12.0, false, true, neon);
                        ui.painter().text(egui::pos2(hero_r.left() + 22.0, hero_r.top() + 30.0), egui::Align2::LEFT_CENTER, &eng.pack_name, egui::FontId::proportional(22.0), egui::Color32::WHITE);
                        ui.painter().text(egui::pos2(hero_r.left() + 22.0, hero_r.top() + 58.0), egui::Align2::LEFT_CENTER, format!("Fabric 1.21.1  •  {} модов  •  {} миров", eng.mods.len(), eng.worlds.len()), egui::FontId::monospace(12.5), neon);
                        ui.painter().text(egui::pos2(hero_r.left() + 22.0, hero_r.top() + 86.0), egui::Align2::LEFT_CENTER, "Нативный Rust + OpenGL FBO интерфейс с аппаратным ускорением и живым HUD", egui::FontId::proportional(12.5), egui::Color32::from_rgb(175, 190, 210));

                        ui.add_space(16.0);
                        let card_w = (cw - 14.0) * 0.5;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 14.0;
                            if mc_btn(ui, egui::vec2(card_w, 54.0), "🌍  Одиночная игра  →", neon, true) { eng.worlds = scan_worlds(&eng.game_dir); eng.sub_page = 1; eng.tab_anim_t = 0.0; }
                            if mc_btn(ui, egui::vec2(card_w, 54.0), "🌐  Сетевая игра  →", neon, false) { eng.popular_servers = default_popular_servers(); eng.my_servers = load_my_servers(&eng.game_dir); eng.sub_page = 2; eng.tab_anim_t = 0.0; }
                        });
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 14.0;
                            if mc_btn(ui, egui::vec2(card_w, 54.0), "📦  Моды сборки  →", neon, false) { eng.mods = scan_mods(&eng.game_dir); eng.sub_page = 4; eng.tab_anim_t = 0.0; }
                            if mc_btn(ui, egui::vec2(card_w, 54.0), "🎨  Кастомизация темы  →", neon, false) { eng.sub_page = 5; eng.tab_anim_t = 0.0; }
                        });
                    } else if eng.sub_page == 1 {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("ОДИНОЧНАЯ ИГРА").size(20.0).strong().color(egui::Color32::WHITE));
                            ui.add_space(16.0);
                            if mc_btn(ui, egui::vec2(170.0, 34.0), "+ Создать мир", neon, true) { eng.sub_page = 8; eng.tab_anim_t = 0.0; }
                        });
                        ui.add_space(12.0);
                        egui::ScrollArea::vertical().max_height(content_rect.height() - 100.0).show(ui, |ui| {
                            if eng.worlds.is_empty() {
                                ui.label(egui::RichText::new("Миров пока нет. Нажмите «+ Создать мир» выше!").color(egui::Color32::from_rgb(165, 180, 200)));
                            } else {
                                for (idx, w) in eng.worlds.iter().enumerate() {
                                    let sel = idx == eng.selected_world;
                                    let (r, resp) = ui.allocate_exact_size(egui::vec2(cw - 10.0, 56.0), egui::Sense::click());
                                    glass_card(ui.painter(), r, 10.0, resp.hovered(), sel, neon);
                                    ui.painter().text(egui::pos2(r.left() + 18.0, r.top() + 20.0), egui::Align2::LEFT_CENTER, format!("🌍  {}", w), egui::FontId::proportional(15.0), egui::Color32::WHITE);
                                    ui.painter().text(egui::pos2(r.left() + 18.0, r.top() + 40.0), egui::Align2::LEFT_CENTER, format!("Папка: saves/{}", w), egui::FontId::monospace(11.0), if sel { neon } else { egui::Color32::from_rgb(145, 160, 180) });
                                    if resp.clicked() {
                                        if sel { eng.pending_cmd = format!("WORLD:{}", w); } else { eng.selected_world = idx; }
                                    }
                                    ui.add_space(8.0);
                                }
                            }
                        });
                        ui.add_space(10.0);
                        if mc_btn(ui, egui::vec2(220.0, 38.0), "▶  Играть в выбранном мире", neon, true) {
                            if let Some(w) = eng.worlds.get(eng.selected_world) { eng.pending_cmd = format!("WORLD:{}", w); }
                        }
                    } else if eng.sub_page == 8 {
                        ui.label(egui::RichText::new("СОЗДАНИЕ НОВОГО МИРА").size(20.0).strong().color(egui::Color32::WHITE));
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Название мира:").size(14.0).color(egui::Color32::from_rgb(190, 205, 225)));
                            ui.add(egui::TextEdit::singleline(&mut eng.new_world_name).desired_width(280.0));
                        });
                        ui.add_space(10.0);
                        let modes = ["Режим игры: Выживание", "Режим игры: Творческий", "Режим игры: Хардкор"];
                        if mc_btn(ui, egui::vec2(380.0, 38.0), modes[eng.new_world_mode % 3], neon, false) { eng.new_world_mode = (eng.new_world_mode + 1) % 3; }
                        ui.add_space(8.0);
                        let diffs = ["Сложность: Мирная", "Сложность: Лёгкая", "Сложность: Нормальная", "Сложность: Сложная"];
                        if mc_btn(ui, egui::vec2(380.0, 38.0), diffs[eng.new_world_diff % 4], neon, false) { eng.new_world_diff = (eng.new_world_diff + 1) % 4; }
                        ui.add_space(8.0);
                        if mc_btn(ui, egui::vec2(380.0, 38.0), &format!("Использование читов: {}", if eng.new_world_cheats { "ВКЛ" } else { "ВЫКЛ" }), neon, eng.new_world_cheats) { eng.new_world_cheats = !eng.new_world_cheats; }
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 12.0;
                            if mc_btn(ui, egui::vec2(210.0, 40.0), "✔  Создать и играть", neon, true) {
                                eng.pending_cmd = format!("NEW_WORLD:{}|{}|{}|{}", eng.new_world_name.trim(), eng.new_world_mode, eng.new_world_diff, if eng.new_world_cheats { 1 } else { 0 });
                            }
                            if mc_btn(ui, egui::vec2(158.0, 40.0), "Отмена", neon, false) { eng.sub_page = 1; }
                        });
                    } else if eng.sub_page == 2 {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            if mc_btn(ui, egui::vec2(210.0, 36.0), "★  Популярные серверы", neon, eng.mp_tab == 0) { eng.mp_tab = 0; eng.selected_srv = 0; }
                            if mc_btn(ui, egui::vec2(210.0, 36.0), "🌐  Мои серверы", neon, eng.mp_tab == 1) { eng.mp_tab = 1; eng.selected_srv = 0; }
                        });
                        ui.add_space(10.0);
                        if eng.mp_tab == 1 {
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(&mut eng.srv_name_input).hint_text("Название").desired_width(160.0));
                                ui.add(egui::TextEdit::singleline(&mut eng.ip_input).hint_text("IP:порт (192.168.1.1:25565)").desired_width(240.0));
                                if mc_btn(ui, egui::vec2(120.0, 30.0), "+ Добавить", neon, true) && !eng.ip_input.trim().is_empty() {
                                    let ip = eng.ip_input.trim().to_owned();
                                    let nm = if eng.srv_name_input.trim().is_empty() { "Сервер".to_owned() } else { eng.srv_name_input.trim().to_owned() };
                                    eng.my_servers.push(ServerEntry { name: nm, ip: ip.clone(), ping_ms: None });
                                    save_my_servers(&eng.game_dir, &eng.my_servers);
                                    eng.ip_input.clear();
                                }
                            });
                            ui.add_space(8.0);
                        }
                        let list = if eng.mp_tab == 0 { &eng.popular_servers } else { &eng.my_servers };
                        egui::ScrollArea::vertical().max_height(content_rect.height() - 145.0).show(ui, |ui| {
                            if list.is_empty() {
                                ui.label(egui::RichText::new("Список серверов пуст. Добавьте сервер выше.").color(egui::Color32::from_rgb(165, 180, 200)));
                            } else {
                                for (idx, srv) in list.iter().enumerate() {
                                    let sel = idx == eng.selected_srv;
                                    let ptxt = match srv.ping_ms { Some(ms) => format!("● {} мс", ms), None => "○ Офлайн".to_owned() };
                                    let (r, resp) = ui.allocate_exact_size(egui::vec2(cw - 10.0, 52.0), egui::Sense::click());
                                    glass_card(ui.painter(), r, 10.0, resp.hovered(), sel, neon);
                                    ui.painter().text(egui::pos2(r.left() + 18.0, r.top() + 18.0), egui::Align2::LEFT_CENTER, &srv.name, egui::FontId::proportional(14.5), egui::Color32::WHITE);
                                    ui.painter().text(egui::pos2(r.left() + 18.0, r.top() + 36.0), egui::Align2::LEFT_CENTER, &srv.ip, egui::FontId::monospace(11.5), egui::Color32::from_rgb(155, 170, 190));
                                    ui.painter().text(egui::pos2(r.right() - 18.0, r.center().y), egui::Align2::RIGHT_CENTER, &ptxt, egui::FontId::monospace(12.0), if srv.ping_ms.is_some() { neon } else { egui::Color32::from_rgb(140, 150, 165) });
                                    if resp.clicked() {
                                        if sel { eng.pending_cmd = format!("SERVER:{}", srv.ip); } else { eng.selected_srv = idx; }
                                    }
                                    ui.add_space(7.0);
                                }
                            }
                        });
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            if mc_btn(ui, egui::vec2(190.0, 36.0), "▶  Подключиться", neon, true) {
                                let cur_list = if eng.mp_tab == 0 { &eng.popular_servers } else { &eng.my_servers };
                                if let Some(s) = cur_list.get(eng.selected_srv) { eng.pending_cmd = format!("SERVER:{}", s.ip); }
                            }
                            if eng.mp_tab == 1 {
                                if mc_btn(ui, egui::vec2(150.0, 36.0), "Удалить", egui::Color32::from_rgb(240, 85, 85), false) && !eng.my_servers.is_empty() {
                                    eng.my_servers.remove(eng.selected_srv.min(eng.my_servers.len() - 1));
                                    eng.selected_srv = 0;
                                    save_my_servers(&eng.game_dir, &eng.my_servers);
                                }
                            } else if mc_btn(ui, egui::vec2(150.0, 36.0), "Обновить", neon, false) {
                                eng.popular_servers = default_popular_servers();
                            }
                        });
                    } else if eng.sub_page == 3 {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if mc_btn(ui, egui::vec2(130.0, 34.0), "Графика", neon, eng.settings_tab == 0) { eng.settings_tab = 0; }
                            if mc_btn(ui, egui::vec2(130.0, 34.0), "Звук", neon, eng.settings_tab == 1) { eng.settings_tab = 1; }
                            if mc_btn(ui, egui::vec2(130.0, 34.0), "Управление", neon, eng.settings_tab == 2) { eng.settings_tab = 2; }
                            if mc_btn(ui, egui::vec2(145.0, 34.0), "Дополнительно", neon, eng.settings_tab == 3) { eng.settings_tab = 3; }
                        });
                        ui.add_space(12.0);
                        egui::ScrollArea::vertical().max_height(content_rect.height() - 110.0).show(ui, |ui| {
                            if eng.settings_tab == 0 {
                                ui.add(egui::Slider::new(&mut eng.opt_fov, 30.0..=110.0).text("Поле зрения (FOV)"));
                                ui.add(egui::Slider::new(&mut eng.opt_rd, 2..=32).text("Дальность прорисовки (чанки)"));
                                ui.add(egui::Slider::new(&mut eng.opt_fps, 30..=260).text("Макс. частота кадров (FPS)"));
                                ui.add(egui::Slider::new(&mut eng.opt_gamma, 0.0..=1.0).text("Яркость"));
                                ui.add_space(6.0);
                                let pt_lbl = match eng.opt_particles { 1 => "Частицы: Меньше", 2 => "Частицы: Минимум", _ => "Частицы: Все" };
                                if mc_btn(ui, egui::vec2(340.0, 34.0), pt_lbl, neon, false) { eng.opt_particles = (eng.opt_particles + 1) % 3; }
                                ui.add_space(6.0);
                                let cl_lbl = match eng.opt_clouds { 1 => "Облака: Быстро", 2 => "Облака: Выкл", _ => "Облака: Детально" };
                                if mc_btn(ui, egui::vec2(340.0, 34.0), cl_lbl, neon, false) { eng.opt_clouds = (eng.opt_clouds + 1) % 3; }
                            } else if eng.settings_tab == 1 {
                                ui.add(egui::Slider::new(&mut eng.opt_sound, 0.0..=1.0).text("Общая громкость"));
                                ui.add_space(8.0);
                                ui.add(egui::Slider::new(&mut eng.opt_music, 0.0..=1.0).text("Музыка"));
                            } else if eng.settings_tab == 2 {
                                ui.add(egui::Slider::new(&mut eng.opt_sens, 0.0..=1.0).text("Чувствительность мыши"));
                                ui.add_space(8.0);
                                if mc_btn(ui, egui::vec2(340.0, 34.0), &format!("Автопрыжок: {}", if eng.opt_autojump { "ВКЛ" } else { "ВЫКЛ" }), neon, eng.opt_autojump) { eng.opt_autojump = !eng.opt_autojump; }
                                ui.add_space(10.0);
                                ui.label(egui::RichText::new("Горячие клавиши клиента:").size(13.0).color(neon));
                                ui.label(egui::RichText::new("  WASD — Движение  |  E — Инвентарь  |  ESC — Пауза  |  T — Чат").size(12.0).color(egui::Color32::from_rgb(185, 200, 220)));
                                ui.add_space(6.0);
                                if mc_btn(ui, egui::vec2(340.0, 34.0), "⌨  Сбросить клавиши на стандарт (WASD)", neon, false) {
                                    let opt_p = eng.game_dir.join("options.txt");
                                    if let Ok(raw) = std::fs::read_to_string(&opt_p) {
                                        let filtered: Vec<&str> = raw.lines().filter(|l| !l.starts_with("key_key.")).collect();
                                        let _ = std::fs::write(&opt_p, filtered.join("
") + "
");
                                    }
                                    eng.pending_cmd = "RELOAD_OPTS".to_owned();
                                }
                            } else {
                                if mc_btn(ui, egui::vec2(340.0, 34.0), &format!("Покачивание камеры: {}", if eng.opt_bobbing { "ВКЛ" } else { "ВЫКЛ" }), neon, eng.opt_bobbing) { eng.opt_bobbing = !eng.opt_bobbing; }
                                ui.add_space(6.0);
                                if mc_btn(ui, egui::vec2(340.0, 34.0), &format!("Тени сущностей: {}", if eng.opt_shadows { "ВКЛ" } else { "ВЫКЛ" }), neon, eng.opt_shadows) { eng.opt_shadows = !eng.opt_shadows; }
                                ui.add_space(10.0);
                                ui.label(egui::RichText::new(format!("Пакеты ресурсов ({} в resourcepacks/):", eng.res_packs.len())).size(13.0).color(neon));
                                for rp in &eng.res_packs {
                                    ui.label(egui::RichText::new(format!("  🎨 {}", rp)).size(12.0).color(egui::Color32::from_rgb(190, 205, 225)));
                                }
                            }
                        });
                        ui.add_space(10.0);
                        if mc_btn(ui, egui::vec2(240.0, 38.0), "✔  Применить и сохранить", neon, true) {
                            save_options(&eng.game_dir, eng.opt_fov, eng.opt_rd, eng.opt_fps, eng.opt_gamma, eng.opt_sound, eng.opt_music, eng.opt_sens, eng.opt_bobbing, eng.opt_autojump, eng.opt_shadows, eng.opt_particles, eng.opt_clouds);
                            eng.pending_cmd = "RELOAD_OPTS".to_owned();
                            eng.sub_page = 0;
                        }
                    } else if eng.sub_page == 4 {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Поиск мода:").size(13.5).color(egui::Color32::from_rgb(190, 205, 225)));
                            ui.add(egui::TextEdit::singleline(&mut eng.mod_search).hint_text("Введите название...").desired_width(cw - 120.0));
                        });
                        ui.add_space(10.0);
                        let q = eng.mod_search.to_lowercase();
                        let filtered: Vec<(usize, ModEntry)> = eng.mods.iter().enumerate().filter(|(_, m)| q.is_empty() || m.name.to_lowercase().contains(&q)).map(|(i, m)| (i, m.clone())).collect();
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 14.0;
                            let left_w = cw * 0.56;
                            let right_w = cw - left_w - 14.0;
                            egui::ScrollArea::vertical().max_height(content_rect.height() - 75.0).show(ui, |ui| {
                                ui.set_width(left_w - 6.0);
                                for (orig_idx, m) in &filtered {
                                    let sel = *orig_idx == eng.selected_mod;
                                    let (r, resp) = ui.allocate_exact_size(egui::vec2(left_w - 12.0, 46.0), egui::Sense::click());
                                    glass_card(ui.painter(), r, 9.0, resp.hovered(), sel, neon);
                                    ui.painter().text(egui::pos2(r.left() + 14.0, r.top() + 16.0), egui::Align2::LEFT_CENTER, &m.name, egui::FontId::proportional(13.5), egui::Color32::WHITE);
                                    ui.painter().text(egui::pos2(r.left() + 14.0, r.top() + 33.0), egui::Align2::LEFT_CENTER, &m.version, egui::FontId::monospace(11.0), neon);
                                    if resp.clicked() { eng.selected_mod = *orig_idx; }
                                    ui.add_space(6.0);
                                }
                            });
                            ui.vertical(|ui| {
                                ui.set_width(right_w);
                                ui.set_min_height(content_rect.height() - 75.0);
                                let card_r = ui.max_rect();
                                glass_card(ui.painter(), card_r, 12.0, false, false, neon);
                                ui.add_space(14.0);
                                ui.horizontal(|ui| { ui.add_space(14.0); ui.vertical(|ui| {
                                    if let Some(m) = eng.mods.get(eng.selected_mod) {
                                        ui.label(egui::RichText::new(&m.name).size(17.0).strong().color(egui::Color32::WHITE));
                                        ui.add_space(4.0);
                                        ui.label(egui::RichText::new(format!("Версия: {}", m.version)).size(12.5).monospace().color(neon));
                                        ui.add_space(8.0);
                                        ui.label(egui::RichText::new(format!("Файл: {}", m.file_name)).size(12.0).color(egui::Color32::from_rgb(165, 180, 200)));
                                        ui.label(egui::RichText::new("Зависимости: Fabric Loader 1.21.1").size(12.0).color(egui::Color32::from_rgb(165, 180, 200)));
                                        ui.add_space(16.0);
                                        if mc_btn(ui, egui::vec2(right_w - 36.0, 38.0), "🌐  Открыть на Modrinth", neon, true) {
                                            let url = format!("https://modrinth.com{}", m.slug);
                                            let _ = std::process::Command::new("xdg-open").arg(url).spawn();
                                        }
                                    }
                                }); });
                            });
                        });
                    } else if eng.sub_page == 5 {
                        ui.label(egui::RichText::new("КАСТОМИЗАЦИЯ ИНТЕРФЕЙСА И HUD").size(20.0).strong().color(egui::Color32::WHITE));
                        ui.add_space(14.0);
                        if mc_btn(ui, egui::vec2(400.0, 38.0), &format!("Акцентная тема: {}", theme_name), neon, true) { eng.theme_idx = (eng.theme_idx + 1) % themes.len(); }
                        ui.add_space(10.0);
                        if mc_btn(ui, egui::vec2(400.0, 38.0), &format!("Неоновые сферы на фоне: {}", if eng.show_spheres { "ВКЛ" } else { "ВЫКЛ" }), neon, false) { eng.show_spheres = !eng.show_spheres; }
                        ui.add_space(10.0);
                        if mc_btn(ui, egui::vec2(400.0, 38.0), &format!("Карбоновая сетка: {}", if eng.show_grid { "ВКЛ" } else { "ВЫКЛ" }), neon, false) { eng.show_grid = !eng.show_grid; }
                        ui.add_space(10.0);
                        ui.add(egui::Slider::new(&mut eng.orb_speed, 0.2..=3.0).text("Скорость движения сфер"));
                        ui.add_space(10.0);
                        let p_modes = ["Частицы фона: Выкл", "Частицы фона: Искры", "Частицы фона: Снег"];
                        if mc_btn(ui, egui::vec2(400.0, 38.0), p_modes[eng.bg_particle_mode % 3], neon, false) { eng.bg_particle_mode = (eng.bg_particle_mode + 1) % 3; }
                    }
                        });
                    });
                });
            });
        });
    });
    });

    let clipped = eng.ctx.tessellate(full_output.shapes, ppp);
    static LOGGED_ONCE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !LOGGED_ONCE.swap(true, std::sync::atomic::Ordering::Relaxed) {
        eprintln!("[Rust] First renderFrame: mode={} {}x{} clipped_shapes={}", screen_mode, width, height, clipped.len());
    }
    unsafe {
        let _guard = GlStateGuard::capture(&eng.gl);
        if eng.fbo.is_none() || eng.tex.is_none() {
            if let (Ok(fbo), Ok(tex)) = (eng.gl.create_framebuffer(), eng.gl.create_texture()) {
                eng.fbo = Some(fbo);
                eng.tex = Some(tex);
            }
        }
        if screen_mode == 0 {
            eng.gl.viewport(0, 0, width, height);
            eng.gl.pixel_store_i32(glow::UNPACK_ROW_LENGTH, 0);
            eng.gl.disable(glow::DEPTH_TEST);
            eng.gl.enable(glow::BLEND);
            eng.gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
            eng.painter.paint_and_update_textures([width as u32, height as u32], ppp, &clipped, &full_output.textures_delta);
        } else if let (Some(fbo), Some(tex)) = (eng.fbo, eng.tex) {
            if eng.fbo_size != (width, height) {
                eng.fbo_size = (width, height);
                eng.gl.bind_texture(glow::TEXTURE_2D, Some(tex));
                eng.gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, width, height, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(None));
                eng.gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
                eng.gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
                eng.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
                eng.gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
            } else {
                eng.gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            }
            eng.gl.viewport(0, 0, width, height);
            eng.gl.pixel_store_i32(glow::UNPACK_ROW_LENGTH, 0);
            eng.gl.clear_color(0.051, 0.059, 0.078, 1.0);
            eng.gl.clear(glow::COLOR_BUFFER_BIT);
            eng.gl.disable(glow::DEPTH_TEST);
            eng.gl.enable(glow::BLEND);
            eng.gl.blend_func(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA);
            eng.painter.paint_and_update_textures([width as u32, height as u32], ppp, &clipped, &full_output.textures_delta);
            eng.gl.disable(glow::SCISSOR_TEST);
            eng.gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(fbo));
            eng.gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, NonZeroU32::new(_guard.prev_fbo as u32).map(glow::NativeFramebuffer));
            eng.gl.blit_framebuffer(0, 0, width, height, 0, 0, width, height, glow::COLOR_BUFFER_BIT, glow::NEAREST);
        }
    }
    eng.pending_action
}

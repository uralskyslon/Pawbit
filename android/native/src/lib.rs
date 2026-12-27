use jni::{
    objects::{JClass, JString},
    sys::{jint, jintArray, jlong, jstring},
    JNIEnv,
};
use pawbit::sdk;
use pawbit::{
    art,
    collection::{Collection, Kind},
    game::Game,
};
use std::sync::{Mutex, OnceLock};
mod mobile;
use pawbit::atelier;
use pawbit::life::Life;
use pawbit::pet::{Interaction, PetKind, PetState};
use std::time::{SystemTime, UNIX_EPOCH};
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_decorLayer(
    env: JNIEnv,
    _: JClass,
    decor: jint,
    hat: jint,
) -> jintArray {
    let pixels = if let Some(item) = atelier()
        .get(hat as usize)
        .filter(|i| i.kind == sdk::Type::Hat)
    {
        sdk::render_hat(item)
    } else {
        if decor > 0 {
            art::render_decor_asset((decor - 1) as usize)
        } else {
            vec![0; art::WIDTH * art::HEIGHT]
        }
    };
    let Ok(a) = env.new_int_array(pixels.len() as jint) else {
        return std::ptr::null_mut();
    };
    let pixels: Vec<i32> = pixels.into_iter().map(|p| p as i32).collect();
    if env.set_int_array_region(&a, 0, &pixels).is_err() {
        return std::ptr::null_mut();
    }
    a.into_raw()
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_mobileName(
    env: JNIEnv,
    _: JClass,
    id: jint,
) -> jstring {
    let s = if (0..atelier::TOTAL as i32).contains(&id) {
        atelier::name(id as usize)
    } else {
        String::new()
    };
    env.new_string(s)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_mobileGet(
    _: JNIEnv,
    _: JClass,
    field: jint,
) -> jint {
    let s = state().lock().unwrap();
    match field {
        0 => s.mobile.skin,
        1 => s.mobile.hat,
        2 => s.mobile.theme,
        _ => {
            return if field >= 1000
                && s.mobile
                    .owned
                    .get((field - 1000) as usize)
                    .copied()
                    .unwrap_or(false)
            {
                1
            } else {
                0
            }
        }
    }
    .map(|n| n as jint)
    .unwrap_or(-1)
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_mobileSelect(
    _: JNIEnv,
    _: JClass,
    id: jint,
) -> jint {
    if id < 0 {
        return 0;
    }
    let mut s = state().lock().unwrap();
    s.mobile.select(id as usize) as jint
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_mobileClear(_: JNIEnv, _: JClass, kind: jint) {
    let mut s = state().lock().unwrap();
    match kind {
        0 => s.mobile.skin = None,
        1 => s.mobile.hat = None,
        2 => s.mobile.theme = None,
        _ => {}
    }
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_themeColor(_: JNIEnv, _: JClass) -> jint {
    let s = state().lock().unwrap();
    s.mobile
        .theme
        .map(atelier::theme)
        .unwrap_or(pawbit::ui::THEME_COLORS[s.collection.theme as usize % 12]) as jint
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_mobileColor(
    _: JNIEnv,
    _: JClass,
    id: jint,
) -> jint {
    if id >= 0 && (id as usize) < atelier::TOTAL && atelier::kind(id as usize) == 2 {
        atelier::theme(id as usize) as jint
    } else {
        0
    }
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_mobileFrame(
    env: JNIEnv,
    _: JClass,
    id: jint,
    pose: jint,
) -> jintArray {
    let id = id as usize;
    let p = if id < atelier::TOTAL && atelier::kind(id) == 0 {
        atelier::frame(Some(id), None, pose.max(0) as usize % art::POSES)
    } else {
        atelier::hat_layer(id)
    };
    let Ok(a) = env.new_int_array(p.len() as jint) else {
        return std::ptr::null_mut();
    };
    let p: Vec<i32> = p.into_iter().map(|n| n as i32).collect();
    if env.set_int_array_region(&a, 0, &p).is_err() {
        return std::ptr::null_mut();
    }
    a.into_raw()
}
fn atelier() -> &'static Vec<sdk::Item> {
    static ITEMS: OnceLock<Vec<sdk::Item>> = OnceLock::new();
    ITEMS.get_or_init(|| {
        include_str!("../../../collections/atelier/pack.txt")
            .lines()
            .filter_map(|s| sdk::parse_line(s).ok())
            .collect()
    })
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_atelierName(
    env: JNIEnv,
    _: JClass,
    index: jint,
) -> jstring {
    let name = atelier()
        .get(index as usize)
        .map(|i| i.name.as_str())
        .unwrap_or("");
    env.new_string(name)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_atelierFrame(
    env: JNIEnv,
    _: JClass,
    skin: jint,
    decor: jint,
    custom_skin: jint,
    hat: jint,
    pose: jint,
) -> jintArray {
    let mut pixels = atelier()
        .get(custom_skin as usize)
        .filter(|i| i.kind == sdk::Type::Skin)
        .map(|i| sdk::render_item(i, pose as usize % art::POSES))
        .unwrap_or_else(|| art::render(skin.max(0) as u32, pose as usize % art::POSES));
    let overlay = atelier()
        .get(hat as usize)
        .filter(|i| i.kind == sdk::Type::Hat)
        .map(sdk::render_hat)
        .or_else(|| {
            if decor <= 0 {
                return None;
            }
            Some(art::render_decor_asset((decor - 1) as usize))
        });
    if let Some(overlay) = overlay {
        for (p, o) in pixels.iter_mut().zip(overlay) {
            if o != 0 {
                *p = o;
            }
        }
    }
    let Ok(array) = env.new_int_array(pixels.len() as i32) else {
        return std::ptr::null_mut();
    };
    let pixels: Vec<i32> = pixels.into_iter().map(|p| p as i32).collect();
    if env.set_int_array_region(&array, 0, &pixels).is_err() {
        return std::ptr::null_mut();
    }
    array.into_raw()
}

#[derive(Default)]
struct State {
    game: Game,
    collection: Collection,
    mobile: mobile::Mobile,
    pet: PetState,
    life: Life,
}
impl State {
    fn mobile_reward(&mut self, now: u64, rare: bool, cost: u64) -> Option<usize> {
        let seed = now
            ^ self.game.clicks.rotate_left(13)
            ^ self.collection.sequence.wrapping_mul(0x9e3779b97f4a7c15);
        let seed = (seed ^ (seed >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        let id = self.mobile.reward(seed ^ (seed >> 27))?;
        self.collection.spent = self.collection.spent.saturating_add(cost);
        self.collection.sequence = self.collection.sequence.wrapping_add(1);
        if rare {
            self.collection.rare_next = now + 1800;
        } else {
            self.collection.next_chest = now + 1800;
        }
        Some(id)
    }
}
fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(State::default()))
}
fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn to_java(env: &JNIEnv, s: String) -> jstring {
    env.new_string(s)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_lifeGet(
    _: JNIEnv,
    _: JClass,
    field: jint,
) -> jlong {
    let s = state().lock().unwrap();
    let l = &s.life;
    match field {
        0 => l.room as i64,
        1 => l.furniture as i64,
        2 => l.first_seen as i64,
        3 => l.focus_end as i64,
        4 => l.sessions as i64,
        5 => l.milestones as i64,
        6 => l.tasks.len() as i64,
        7 => l.active_seconds.min(i64::MAX as u64) as i64,
        _ => 0,
    }
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_lifeText(
    env: JNIEnv,
    _: JClass,
    index: jint,
) -> jstring {
    let s = state().lock().unwrap();
    let text = s
        .life
        .tasks
        .get(index as usize)
        .map(|t| {
            format!(
                "{} · {} · +{} · {}",
                t.title,
                if t.weekly { "неделя" } else { "день" },
                t.reward,
                if t.completed_period == Some(Life::period(now_seconds(), t.weekly)) {
                    "Готово"
                } else {
                    "Выполнить"
                }
            )
        })
        .unwrap_or_default();
    to_java(&env, text)
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_lifeAction(
    _: JNIEnv,
    _: JClass,
    action: jint,
    value: jint,
) -> jlong {
    let mut s = state().lock().unwrap();
    let now = now_seconds();
    let mut reward = 0;
    match action {
        0 if (0..4).contains(&value) => s.life.room = value as usize,
        1 if (0..4).contains(&value) => s.life.furniture ^= 1 << value,
        2 if value >= 0 => reward = s.life.complete(value as usize, now),
        3 => return s.life.start_focus(value as u64, now) as i64,
        4 => reward = s.life.finish_focus(now),
        5 => s.life.cancel_focus(),
        6 if value >= 0 => return s.life.remove_task(value as usize) as i64,
        7 if value > 0 => s.life.active_seconds = s.life.active_seconds.saturating_add(value as u64),
        _ => return 0,
    }
    s.game.clicks = s.game.clicks.saturating_add(reward);
    let clicks = s.game.clicks;
    let pet = s.pet.clone();
    s.life.observe(clicks, &pet);
    if action <= 1 {
        1
    } else {
        reward as i64
    }
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_addTask(
    mut env: JNIEnv,
    _: JClass,
    title: JString,
    weekly: jint,
    reward: jint,
) -> jint {
    let Ok(title): Result<String, _> = env.get_string(&title).map(Into::into) else {
        return 0;
    };
    state()
        .lock()
        .unwrap()
        .life
        .add_task(&title, weekly != 0, reward.max(0) as u64) as jint
}
fn read_pixels(env: &JNIEnv, a: &jni::objects::JIntArray) -> Option<Vec<u32>> {
    let mut p = vec![0i32; art::WIDTH * art::HEIGHT];
    env.get_int_array_region(a, 0, &mut p).ok()?;
    Some(p.into_iter().map(|n| n as u32).collect())
}
fn java_pixels(env: &JNIEnv, p: Vec<u32>) -> jintArray {
    let Ok(a) = env.new_int_array(p.len() as jint) else {
        return std::ptr::null_mut();
    };
    let p: Vec<i32> = p.into_iter().map(|n| n as i32).collect();
    if env.set_int_array_region(&a, 0, &p).is_err() {
        return std::ptr::null_mut();
    }
    a.into_raw()
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_tappyFrame(
    env: JNIEnv,
    _: JClass,
    a: jni::objects::JIntArray,
    pose: jint,
) -> jintArray {
    let Some(p) = read_pixels(&env, &a) else {
        return std::ptr::null_mut();
    };
    java_pixels(&env, pawbit::room::tappy(p, pose.max(0) as usize))
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_roomFrame(
    env: JNIEnv,
    _: JClass,
    a: jni::objects::JIntArray,
) -> jintArray {
    let Some(p) = read_pixels(&env, &a) else {
        return std::ptr::null_mut();
    };
    let s = state().lock().unwrap();
    java_pixels(
        &env,
        pawbit::room::render(s.life.room, s.life.furniture, &p),
    )
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_exportBackup(
    mut env: JNIEnv,
    _: JClass,
    custom: JString,
) -> jstring {
    let custom: String = env.get_string(&custom).map(Into::into).unwrap_or_default();
    let s = state().lock().unwrap();
    let ext = format!("A1\n{}\n{}", s.mobile.encode(), custom);
    to_java(
        &env,
        pawbit::life::backup([
            &s.game.encode(),
            &s.collection.encode(),
            &s.pet.encode(),
            &s.life.encode(),
            &ext,
        ]),
    )
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_importBackup(
    mut env: JNIEnv,
    _: JClass,
    data: JString,
) -> jstring {
    let Ok(data): Result<String, _> = env.get_string(&data).map(Into::into) else {
        return std::ptr::null_mut();
    };
    let Some(lines) = pawbit::life::restore(&data) else {
        return std::ptr::null_mut();
    };
    let game = Game::decode(&lines[0]).unwrap();
    let collection = Collection::decode(&lines[1]).unwrap();
    let pet = PetState::decode(&lines[2]).unwrap();
    let life = Life::decode(&lines[3]).unwrap();
    let ext: Vec<_> = lines[4].lines().collect();
    let mobile = if ext.first() == Some(&"A1") {
        let Some(m) = ext.get(1).and_then(|v| mobile::Mobile::decode(v)) else {
            return std::ptr::null_mut();
        };
        m
    } else {
        mobile::Mobile::default()
    };
    *state().lock().unwrap() = State {
        game,
        collection,
        pet,
        life,
        mobile,
    };
    to_java(
        &env,
        if ext.first() == Some(&"A1") {
            ext.get(2).unwrap_or(&"").to_string()
        } else {
            String::new()
        },
    )
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_load(mut env: JNIEnv, _: JClass, value: JString) {
    let Ok(s): Result<String, _> = env.get_string(&value).map(Into::into) else {
        return;
    };
    let mut lines = s.lines();
    let game = lines.next().and_then(Game::decode).unwrap_or_default();
    let collection = lines
        .next()
        .and_then(Collection::decode)
        .unwrap_or_default();
    let mobile = lines
        .next()
        .and_then(mobile::Mobile::decode)
        .unwrap_or_default();
    let mut pet = lines.next().and_then(PetState::decode).unwrap_or_default();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    pet.advance(now);
    let mut life = lines.next().and_then(Life::decode).unwrap_or_default();
    life.init(now);
    *state().lock().unwrap() = State {
        game,
        collection,
        mobile,
        pet,
        life,
    };
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_snapshot(env: JNIEnv, _: JClass) -> jstring {
    let s = state().lock().unwrap();
    env.new_string(format!(
        "{}\n{}\n{}\n{}\n{}",
        s.game.encode(),
        s.collection.encode(),
        s.mobile.encode(),
        s.pet.encode(),
        s.life.encode()
    ))
    .map(|s| s.into_raw())
    .unwrap_or(std::ptr::null_mut())
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_tap(_: JNIEnv, _: JClass) {
    let mut s = state().lock().unwrap();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    s.pet.advance(now);
    s.game.tap();
    s.pet.interact(Interaction::Pet);
    let clicks = s.game.clicks;
    let pet = s.pet.clone();
    s.life.observe(clicks, &pet);
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_petGet(_: JNIEnv, _: JClass, field: jint) -> jlong {
    let s = state().lock().unwrap();
    match field {
        0 => s.pet.fullness as i64,
        1 => s.pet.energy as i64,
        2 => s.pet.bond as i64,
        3 => s.pet.experience as i64,
        4 => match s.pet.kind {
            PetKind::Puff => 0,
            PetKind::Tappy => 1,
        },
        5 => match s.pet.mood() {
            pawbit::pet::PetMood::Happy => 0,
            pawbit::pet::PetMood::Content => 1,
            pawbit::pet::PetMood::Sleepy => 2,
            pawbit::pet::PetMood::Hungry => 3,
        },
        _ => -1,
    }
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_petInteract(
    _: JNIEnv,
    _: JClass,
    action: jint,
) -> jint {
    let interaction = match action {
        0 => Interaction::Pet,
        1 => Interaction::Feed,
        2 => Interaction::Play,
        3 => Interaction::Rest,
        _ => return 0,
    };
    let mut s = state().lock().unwrap();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    s.pet.advance(now);
    s.pet.interact(interaction);
    1
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_petSetKind(
    _: JNIEnv,
    _: JClass,
    kind: jint,
) -> jint {
    let kind = match kind {
        0 => PetKind::Puff,
        1 => PetKind::Tappy,
        _ => return 0,
    };
    state().lock().unwrap().pet.set_kind(kind);
    1
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_get(_: JNIEnv, _: JClass, field: jint) -> jlong {
    let s = state().lock().unwrap();
    match field {
        0 => s.game.clicks as i64,
        1 => s.collection.available(s.game.clicks) as i64,
        2 => s.collection.available(s.game.clicks) as i64,
        3 => s.game.skin as i64,
        4 => s.collection.theme as i64,
        5 => s.collection.equipped_decor as i64,
        6 => s.collection.next(false) as i64,
        7 => s.collection.next(true) as i64,
        _ => 0,
    }
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_owned(
    _: JNIEnv,
    _: JClass,
    kind: jint,
    id: jint,
) -> jint {
    if id < 0 {
        return 0;
    }
    let s = state().lock().unwrap();
    let k = match kind {
        0 => Kind::Skin,
        1 => Kind::Decor,
        2 => Kind::Theme,
        _ => return 0,
    };
    s.collection.owns(k, id as usize) as jint
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_select(
    _: JNIEnv,
    _: JClass,
    kind: jint,
    id: jint,
) -> jint {
    if id < 0 {
        return 0;
    }
    let mut s = state().lock().unwrap();
    let State {
        game, collection, ..
    } = &mut *s;
    match kind {
        0 => collection.buy_skin(game, id as usize) as jint,
        1 => collection.equip(Kind::Decor, id as usize) as jint,
        2 => collection.equip(Kind::Theme, id as usize) as jint,
        _ => 0,
    }
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_chest(
    _: JNIEnv,
    _: JClass,
    rare: jint,
    now: jlong,
) -> jint {
    let mut s = state().lock().unwrap();
    let clicks = s.game.clicks;
    let now = now.max(0) as u64;
    let cost = if rare != 0 { 5000 } else { 2000 };
    if s.collection.available(clicks) < cost || s.collection.next(rare != 0) > now {
        return -1;
    }
    if s.collection.sequence % 2 == 0 {
        if let Some(id) = s.mobile_reward(now, rare != 0, cost) {
            return 1000 + id as jint;
        }
    }
    match s.collection.open(clicks, now, rare != 0) {
        Some((Kind::Skin, id)) => id as jint,
        Some((Kind::Decor, id)) => 100 + id as jint,
        Some((Kind::Theme, id)) => 200 + id as jint,
        None => s
            .mobile_reward(now, rare != 0, cost)
            .map(|id| 1000 + id as jint)
            .unwrap_or(-1),
    }
}
#[no_mangle]
pub extern "system" fn Java_org_pawbit_app_Core_frame(
    env: JNIEnv,
    _: JClass,
    skin: jint,
    pose: jint,
    decor: jint,
) -> jintArray {
    let mut pixels = art::render(skin.max(0) as u32, pose.max(0) as usize % art::POSES);
    if decor > 0 {
        let mut overlay = pawbit::ui::Surface::new(art::WIDTH, art::HEIGHT);
        overlay.icon(57, 0, (decor - 1) as usize, 1);
        for (p, o) in pixels.iter_mut().zip(overlay.pixels) {
            if o != 0 {
                *p = o;
            }
        }
    }
    let Ok(array) = env.new_int_array(pixels.len() as i32) else {
        return std::ptr::null_mut();
    };
    let pixels: Vec<i32> = pixels.into_iter().map(|p| p as i32).collect();
    if env.set_int_array_region(&array, 0, &pixels).is_err() {
        return std::ptr::null_mut();
    }
    array.into_raw()
}

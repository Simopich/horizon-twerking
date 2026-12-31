//! Classic Skyblock twerk-to-grow mod (`MIT`, pure `horizon-mod-api`).
//!
//! Inspired by *Tree Growing Simulator* / *Twerk It Meal* / *Squat Grow*:
//! repeatedly crouching (Shift) near saplings, crops, sugar cane, or cactus
//! triggers bone meal growth with green particles (`level_event 2011`).

use std::sync::RwLock;

use mod_api::{
    BlockUpdateFlags, Config, ConfigKind, ConfigLoadingEvent, ConfigReloadingEvent, Hooks,
    HostSide, PlayerToggleSneakEvent, RegisterConfigsEvent, ServerHost,
};

pub const DEFAULT_CONFIG_TOML: &str = r#"# Twerk It Meal for Horizon — server configuration
radius = 3
chance = 0.40
grow_sugar_cane_and_cactus = true
max_cane_cactus_height = 3
"#;

#[derive(Debug, Clone)]
pub struct TwerkConfig {
    pub radius: i32,
    pub chance: f32,
    pub grow_sugar_cane_and_cactus: bool,
    pub max_cane_cactus_height: i32,
}

impl Default for TwerkConfig {
    fn default() -> Self {
        Self {
            radius: 3,
            chance: 0.40,
            grow_sugar_cane_and_cactus: true,
            max_cane_cactus_height: 3,
        }
    }
}

impl TwerkConfig {
    pub fn parse(text: &str) -> Self {
        let mut cfg = Self::default();
        for raw in text.lines() {
            let line = raw.split('#').next().unwrap_or("").trim();
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            match k.trim() {
                "radius" => {
                    if let Ok(n) = v.trim().parse::<i32>() {
                        cfg.radius = n.clamp(1, 8);
                    }
                }
                "chance" => {
                    if let Ok(f) = v.trim().parse::<f32>()
                        && f.is_finite()
                    {
                        cfg.chance = f.clamp(0.0, 1.0);
                    }
                }
                "grow_sugar_cane_and_cactus" => {
                    if let Ok(b) = v.trim().parse::<bool>() {
                        cfg.grow_sugar_cane_and_cactus = b;
                    }
                }
                "max_cane_cactus_height" => {
                    if let Ok(n) = v.trim().parse::<i32>() {
                        cfg.max_cane_cactus_height = n.clamp(1, 16);
                    }
                }
                _ => {}
            }
        }
        cfg
    }
}

static CONFIG: RwLock<Option<TwerkConfig>> = RwLock::new(None);

fn current_config() -> TwerkConfig {
    CONFIG
        .read()
        .ok()
        .and_then(|g| g.clone())
        .unwrap_or_default()
}

fn apply_config(text: &str) {
    if let Ok(mut g) = CONFIG.write() {
        *g = Some(TwerkConfig::parse(text));
    }
}

/// Deterministic SplitMix64 PRNG (safe on Desktop, Android, and iOS WASM).
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u32 << 24) as f32)
    }
}

pub fn is_twerk_target(block_id: &str) -> bool {
    block_id.ends_with("_sapling")
        || block_id == "minecraft:mangrove_propagule"
        || block_id == "minecraft:bamboo_sapling"
        || block_id == "minecraft:bamboo"
        || block_id == "minecraft:azalea"
        || block_id == "minecraft:flowering_azalea"
        || block_id == "minecraft:wheat"
        || block_id == "minecraft:carrots"
        || block_id == "minecraft:potatoes"
        || block_id == "minecraft:beetroots"
        || block_id == "minecraft:melon_stem"
        || block_id == "minecraft:pumpkin_stem"
        || block_id == "minecraft:sweet_berry_bush"
        || block_id == "minecraft:cocoa"
        || block_id == "minecraft:kelp"
        || block_id == "minecraft:crimson_fungus"
        || block_id == "minecraft:warped_fungus"
        || block_id == "minecraft:brown_mushroom"
        || block_id == "minecraft:red_mushroom"
}

pub fn is_vertical_reed(block_id: &str) -> bool {
    matches!(block_id, "minecraft:sugar_cane" | "minecraft:cactus")
}

#[derive(Default)]
pub struct Twerking;

#[mod_api::horizon_mod]
impl Hooks for Twerking {
    fn player_toggle_sneak(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerToggleSneakEvent<'_>,
    ) {
        if !event.sneaking {
            return;
        }
        let cfg = current_config();
        let Some(player) = host.player(event.player) else {
            return;
        };
        let Some(level) = player.level(host) else {
            return;
        };
        let Some(pos_f) = player
            .select_entities(host, "@s")
            .and_then(|v| v.into_iter().next())
            .and_then(|e| e.position(host))
        else {
            return;
        };
        let px = pos_f[0].floor() as i32;
        let py = pos_f[1].floor() as i32;
        let pz = pos_f[2].floor() as i32;
        let seed = (level.game_time(host).unwrap_or(1) as u64)
            .wrapping_mul(0x9E37_79B9)
            ^ (px as u64).wrapping_mul(131)
            ^ (pz as u64).wrapping_mul(977)
            ^ (event.player as u64);
        let mut rng = Rng::new(seed);

        let r = cfg.radius;
        for dx in -r..=r {
            for dy in -1..=2 {
                for dz in -r..=r {
                    let p = [px + dx, py + dy, pz + dz];
                    let Some(bid) = level.block(host, p).map(|b| b.id(host)) else {
                        continue;
                    };
                    if is_twerk_target(&bid) {
                        if rng.next_f32() < cfg.chance && level.bone_meal(host, p) {
                            level.level_event(host, 2011, p, 8);
                        }
                    } else if cfg.grow_sugar_cane_and_cactus
                        && is_vertical_reed(&bid)
                        && rng.next_f32() < cfg.chance
                    {
                        // Grow sugar cane / cactus base only if below max height.
                        let below = [p[0], p[1] - 1, p[2]];
                        if level.block(host, below).map(|b| b.id(host)).as_deref() == Some(&bid) {
                            continue;
                        }
                        let mut h = 1;
                        while h < cfg.max_cane_cactus_height {
                            let check = [p[0], p[1] + h, p[2]];
                            match level.block(host, check).map(|b| b.id(host)) {
                                Some(id) if id == bid => h += 1,
                                Some(id) if id == "minecraft:air" => {
                                    if let Some(pk) = host.block_key(&bid)
                                        && let Some(pst) = host.block_state_default(pk)
                                    {
                                        let _ = level.set_block(
                                            host,
                                            check,
                                            pst,
                                            BlockUpdateFlags::CLIENTS,
                                        );
                                        level.level_event(host, 2011, check, 8);
                                    }
                                    break;
                                }
                                _ => break,
                            }
                        }
                    }
                }
            }
        }
    }

    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event.configs.push(Config::new(
            "twerking",
            ConfigKind::Server,
            DEFAULT_CONFIG_TOML,
        ));
    }

    fn config_loading(&self, _host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        if event.config.mod_id == "twerking" {
            apply_config(&event.config.text);
        }
    }

    fn config_reloading(&self, _host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        if event.config.mod_id == "twerking" {
            apply_config(&event.config.text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_parse_and_clamp() {
        let cfg = TwerkConfig::parse("radius = 99\nchance = 2.0\nmax_cane_cactus_height = 50\n");
        assert_eq!(cfg.radius, 8);
        assert_eq!(cfg.chance, 1.0);
        assert_eq!(cfg.max_cane_cactus_height, 16);
    }

    #[test]
    fn targets_and_reeds_classified() {
        assert!(is_twerk_target("minecraft:oak_sapling"));
        assert!(is_twerk_target("minecraft:wheat"));
        assert!(is_twerk_target("minecraft:mangrove_propagule"));
        assert!(is_vertical_reed("minecraft:sugar_cane"));
        assert!(is_vertical_reed("minecraft:cactus"));
        assert!(!is_twerk_target("minecraft:stone"));
    }

    #[test]
    fn rng_small_seeds_well_distributed() {
        let mut high = 0usize;
        let mut low = 0usize;
        for seed in 0..1000u64 {
            let v = Rng::new(seed).next_f32();
            assert!((0.0..1.0).contains(&v));
            if v >= 0.5 {
                high += 1;
            } else {
                low += 1;
            }
        }
        assert!(
            high > 400 && low > 400,
            "expected balanced first rolls across seeds 0..1000, got low={low}, high={high}"
        );
    }
}

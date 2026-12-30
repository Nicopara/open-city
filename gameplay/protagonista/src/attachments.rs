//! Accesorios de armas: 5 ranuras (`Optic`, `Muzzle`, `Barrel`, `Mag`, `Stock`),
//! 5 tipos distintos por ranura (25 en total) con ventajas y desventajas reales
//! aplicadas al arma y a la mira. Lógica pura, sin ventana.
//!
//! Cada arma lleva su [`WeaponLoadout`] (un accesorio por ranura). Todas las
//! ranuras y opciones están disponibles en todas las armas (modo sandbox).

use crate::weapon::WeaponKind;

/// Ranura de accesorio (5 en la fila horizontal del círculo central).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttachmentSlot {
    /// Mirilla (retícula / zoom / ADS).
    Optic,
    /// Boca / cañón (silenciador / compensador / freno).
    Muzzle,
    /// Barril (longitud / velocidad / precisión).
    Barrel,
    /// Cargador (capacidad / recarga / munición).
    Mag,
    /// Culata (retroceso / manejo / estabilidad).
    Stock,
}

impl AttachmentSlot {
    pub const ALL: [AttachmentSlot; 5] = [
        Self::Optic,
        Self::Muzzle,
        Self::Barrel,
        Self::Mag,
        Self::Stock,
    ];
    pub const ACTIVE_V1: [AttachmentSlot; 5] = Self::ALL;

    pub fn index(self) -> usize {
        match self {
            Self::Optic => 0,
            Self::Muzzle => 1,
            Self::Barrel => 2,
            Self::Mag => 3,
            Self::Stock => 4,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Optic => "optic",
            Self::Muzzle => "muzzle",
            Self::Barrel => "barrel",
            Self::Mag => "mag",
            Self::Stock => "stock",
        }
    }

    pub fn from_key(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|slot| slot.key() == s)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Optic => "Mirilla",
            Self::Muzzle => "Boca",
            Self::Barrel => "Barril",
            Self::Mag => "Cargador",
            Self::Stock => "Culata",
        }
    }

    pub fn active_v1(self) -> bool {
        true
    }
}

/// Accesorio concreto (5 tipos × 5 ranuras = 25).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttachmentId {
    // Mirilla (Optic)
    OpticStandard,
    OpticRedDot,
    OpticHolo,
    OpticScope4x,
    OpticScope8x,
    // Boca / Cañón (Muzzle)
    MuzzleStandard,
    MuzzleSuppressor,
    MuzzleCompensator,
    MuzzleBrake,
    MuzzleTactical,
    // Barril (Barrel)
    BarrelStandard,
    BarrelShort,
    BarrelHeavy,
    BarrelLong,
    BarrelRifled,
    // Cargador (Mag)
    MagStandard,
    MagExtended,
    MagFast,
    MagHighVelocity,
    MagDrum,
    // Culata (Stock)
    StockStandard,
    StockFolding,
    StockTactical,
    StockHeavy,
    StockSkeleton,
}

impl AttachmentId {
    pub fn key(self) -> &'static str {
        match self {
            Self::OpticStandard => "optic_standard",
            Self::OpticRedDot => "optic_red_dot",
            Self::OpticHolo => "optic_holo",
            Self::OpticScope4x => "optic_scope_4x",
            Self::OpticScope8x => "optic_scope_8x",
            Self::MuzzleStandard => "muzzle_standard",
            Self::MuzzleSuppressor => "muzzle_suppressor",
            Self::MuzzleCompensator => "muzzle_compensator",
            Self::MuzzleBrake => "muzzle_brake",
            Self::MuzzleTactical => "muzzle_tactical",
            Self::BarrelStandard => "barrel_standard",
            Self::BarrelShort => "barrel_short",
            Self::BarrelHeavy => "barrel_heavy",
            Self::BarrelLong => "barrel_long",
            Self::BarrelRifled => "barrel_rifled",
            Self::MagStandard => "mag_standard",
            Self::MagExtended => "mag_extended",
            Self::MagFast => "mag_fast",
            Self::MagHighVelocity => "mag_high_velocity",
            Self::MagDrum => "mag_drum",
            Self::StockStandard => "stock_standard",
            Self::StockFolding => "stock_folding",
            Self::StockTactical => "stock_tactical",
            Self::StockHeavy => "stock_heavy",
            Self::StockSkeleton => "stock_skeleton",
        }
    }

    pub fn from_key(s: &str) -> Option<Self> {
        // Retrocompatibilidad con guardados antiguos.
        if s == "optic_scope" {
            return Some(Self::OpticScope4x);
        }
        CATALOG.iter().find(|spec| spec.id.key() == s).map(|spec| spec.id)
    }

    pub fn spec(self) -> &'static AttachmentSpec {
        CATALOG.iter().find(|spec| spec.id == self).expect("accesorio en el catálogo")
    }

    pub fn slot(self) -> AttachmentSlot {
        self.spec().slot
    }

    pub fn default_for(slot: AttachmentSlot) -> Self {
        match slot {
            AttachmentSlot::Optic => Self::OpticStandard,
            AttachmentSlot::Muzzle => Self::MuzzleStandard,
            AttachmentSlot::Barrel => Self::BarrelStandard,
            AttachmentSlot::Mag => Self::MagStandard,
            AttachmentSlot::Stock => Self::StockStandard,
        }
    }
}

/// Modificadores multiplicativos sobre los valores base del arma. `1.0` = sin cambio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttachmentMods {
    /// Capacidad del cargador.
    pub mag_capacity: f32,
    /// Duración de la recarga (>1 más lenta).
    pub reload: f32,
    /// Daño por bala.
    pub damage: f32,
    /// Velocidad de la bala.
    pub bullet_speed: f32,
    /// Retroceso (>1 más retroceso).
    pub recoil: f32,
    /// Velocidad de entrada al apuntar/ADS (>1 más rápido).
    pub ads_speed: f32,
    /// Campo visual de la mira (>1 más amplio = menos zoom).
    pub fov: f32,
    /// Ruido del disparo (>1 más ruidoso).
    pub noise: f32,
}

impl Default for AttachmentMods {
    fn default() -> Self {
        Self::NEUTRAL
    }
}

impl AttachmentMods {
    pub const NEUTRAL: Self = Self {
        mag_capacity: 1.0,
        reload: 1.0,
        damage: 1.0,
        bullet_speed: 1.0,
        recoil: 1.0,
        ads_speed: 1.0,
        fov: 1.0,
        noise: 1.0,
    };

    pub fn combine(self, other: Self) -> Self {
        Self {
            mag_capacity: self.mag_capacity * other.mag_capacity,
            reload: self.reload * other.reload,
            damage: self.damage * other.damage,
            bullet_speed: self.bullet_speed * other.bullet_speed,
            recoil: self.recoil * other.recoil,
            ads_speed: self.ads_speed * other.ads_speed,
            fov: self.fov * other.fov,
            noise: self.noise * other.noise,
        }
    }
}

/// Ficha de un accesorio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttachmentSpec {
    pub id: AttachmentId,
    pub slot: AttachmentSlot,
    pub name: &'static str,
    pub short: &'static str,
    pub mods: AttachmentMods,
    pub allowed: &'static [WeaponKind],
    pub plus: &'static [&'static str],
    pub minus: &'static [&'static str],
}

const ALL_WEAPONS: &[WeaponKind] = &[
    WeaponKind::Launcher,
    WeaponKind::Rifle,
    WeaponKind::Pistol,
    WeaponKind::Sniper,
];

/// Catálogo de 25 accesorios (5 por cada una de las 5 ranuras).
pub const CATALOG: &[AttachmentSpec] = &[
    // --- Mirilla (Optic) ---
    AttachmentSpec {
        id: AttachmentId::OpticStandard,
        slot: AttachmentSlot::Optic,
        name: "Mirilla estándar",
        short: "Estándar",
        mods: AttachmentMods::NEUTRAL,
        allowed: ALL_WEAPONS,
        plus: &[],
        minus: &[],
    },
    AttachmentSpec {
        id: AttachmentId::OpticRedDot,
        slot: AttachmentSlot::Optic,
        name: "Punto rojo",
        short: "Punto rojo",
        mods: AttachmentMods { ads_speed: 1.35, fov: 1.18, ..AttachmentMods::NEUTRAL },
        allowed: ALL_WEAPONS,
        plus: &["ADS +35%"],
        minus: &["menos zoom"],
    },
    AttachmentSpec {
        id: AttachmentId::OpticHolo,
        slot: AttachmentSlot::Optic,
        name: "Holográfica",
        short: "Holo",
        mods: AttachmentMods { ads_speed: 1.18, fov: 0.90, recoil: 0.92, ..AttachmentMods::NEUTRAL },
        allowed: ALL_WEAPONS,
        plus: &["ADS +18%", "menos retroceso"],
        minus: &[],
    },
    AttachmentSpec {
        id: AttachmentId::OpticScope4x,
        slot: AttachmentSlot::Optic,
        name: "Visor 4×",
        short: "4×",
        mods: AttachmentMods { ads_speed: 0.78, fov: 0.65, recoil: 0.90, ..AttachmentMods::NEUTRAL },
        allowed: ALL_WEAPONS,
        plus: &["zoom 4×"],
        minus: &["ADS más lento"],
    },
    AttachmentSpec {
        id: AttachmentId::OpticScope8x,
        slot: AttachmentSlot::Optic,
        name: "Visor 8×",
        short: "8×",
        mods: AttachmentMods { ads_speed: 0.60, fov: 0.44, recoil: 0.85, ..AttachmentMods::NEUTRAL },
        allowed: ALL_WEAPONS,
        plus: &["zoom 8×"],
        minus: &["ADS lento"],
    },
    // --- Boca / Cañón (Muzzle) ---
    AttachmentSpec {
        id: AttachmentId::MuzzleStandard,
        slot: AttachmentSlot::Muzzle,
        name: "Boca estándar",
        short: "Estándar",
        mods: AttachmentMods::NEUTRAL,
        allowed: ALL_WEAPONS,
        plus: &[],
        minus: &[],
    },
    AttachmentSpec {
        id: AttachmentId::MuzzleSuppressor,
        slot: AttachmentSlot::Muzzle,
        name: "Silenciador",
        short: "Silenciador",
        mods: AttachmentMods { noise: 0.45, bullet_speed: 0.88, damage: 0.92, ..AttachmentMods::NEUTRAL },
        allowed: ALL_WEAPONS,
        plus: &["menos ruido"],
        minus: &["menos daño/vel"],
    },
    AttachmentSpec {
        id: AttachmentId::MuzzleCompensator,
        slot: AttachmentSlot::Muzzle,
        name: "Compensador",
        short: "Compensador",
        mods: AttachmentMods { recoil: 0.75, noise: 1.35, ..AttachmentMods::NEUTRAL },
        allowed: ALL_WEAPONS,
        plus: &["menos retroceso"],
        minus: &["más ruido"],
    },
    AttachmentSpec {
        id: AttachmentId::MuzzleBrake,
        slot: AttachmentSlot::Muzzle,
        name: "Freno de boca",
        short: "Freno",
        mods: AttachmentMods { recoil: 0.66, damage: 1.06, noise: 1.50, ads_speed: 0.92, ..AttachmentMods::NEUTRAL },
        allowed: ALL_WEAPONS,
        plus: &["retroceso -34%"],
        minus: &["ruido +50%"],
    },
    AttachmentSpec {
        id: AttachmentId::MuzzleTactical,
        slot: AttachmentSlot::Muzzle,
        name: "Supresor táctico",
        short: "Táctico",
        mods: AttachmentMods { noise: 0.60, recoil: 0.88, bullet_speed: 0.96, ads_speed: 0.95, ..AttachmentMods::NEUTRAL },
        allowed: ALL_WEAPONS,
        plus: &["ruido -40%", "retroceso -12%"],
        minus: &["ADS -5%"],
    },
    // --- Barril (Barrel) ---
    AttachmentSpec {
        id: AttachmentId::BarrelStandard,
        slot: AttachmentSlot::Barrel,
        name: "Barril estándar",
        short: "Estándar",
        mods: AttachmentMods::NEUTRAL,
        allowed: ALL_WEAPONS,
        plus: &[],
        minus: &[],
    },
    AttachmentSpec {
        id: AttachmentId::BarrelShort,
        slot: AttachmentSlot::Barrel,
        name: "Barril corto CQB",
        short: "Corto",
        mods: AttachmentMods { ads_speed: 1.28, bullet_speed: 0.86, damage: 0.94, recoil: 1.12, ..AttachmentMods::NEUTRAL },
        allowed: ALL_WEAPONS,
        plus: &["ADS +28%"],
        minus: &["menos vel/daño"],
    },
    AttachmentSpec {
        id: AttachmentId::BarrelHeavy,
        slot: AttachmentSlot::Barrel,
        name: "Barril pesado",
        short: "Pesado",
        mods: AttachmentMods { recoil: 0.78, damage: 1.10, ads_speed: 0.82, ..AttachmentMods::NEUTRAL },
        allowed: ALL_WEAPONS,
        plus: &["daño +10%", "retroceso -22%"],
        minus: &["ADS -18%"],
    },
    AttachmentSpec {
        id: AttachmentId::BarrelLong,
        slot: AttachmentSlot::Barrel,
        name: "Barril largo",
        short: "Largo",
        mods: AttachmentMods { bullet_speed: 1.32, damage: 1.12, ads_speed: 0.78, recoil: 0.92, ..AttachmentMods::NEUTRAL },
        allowed: ALL_WEAPONS,
        plus: &["velocidad +32%"],
        minus: &["ADS -22%"],
    },
    AttachmentSpec {
        id: AttachmentId::BarrelRifled,
        slot: AttachmentSlot::Barrel,
        name: "Barril estriado",
        short: "Estriado",
        mods: AttachmentMods { bullet_speed: 1.18, recoil: 0.84, reload: 1.08, ..AttachmentMods::NEUTRAL },
        allowed: ALL_WEAPONS,
        plus: &["velocidad +18%", "retroceso -16%"],
        minus: &["recarga +8%"],
    },
    // --- Cargador (Mag) ---
    AttachmentSpec {
        id: AttachmentId::MagStandard,
        slot: AttachmentSlot::Mag,
        name: "Cargador estándar",
        short: "Estándar",
        mods: AttachmentMods::NEUTRAL,
        allowed: ALL_WEAPONS,
        plus: &[],
        minus: &[],
    },
    AttachmentSpec {
        id: AttachmentId::MagExtended,
        slot: AttachmentSlot::Mag,
        name: "Cargador ampliado",
        short: "Ampliado",
        mods: AttachmentMods { mag_capacity: 1.5, reload: 1.3, ..AttachmentMods::NEUTRAL },
        allowed: ALL_WEAPONS,
        plus: &["+50% capacidad"],
        minus: &["recarga +30%"],
    },
    AttachmentSpec {
        id: AttachmentId::MagFast,
        slot: AttachmentSlot::Mag,
        name: "Cargador rápido",
        short: "Rápido",
        mods: AttachmentMods { mag_capacity: 0.75, reload: 0.70, ..AttachmentMods::NEUTRAL },
        allowed: ALL_WEAPONS,
        plus: &["recarga -30%"],
        minus: &["-25% capacidad"],
    },
    AttachmentSpec {
        id: AttachmentId::MagHighVelocity,
        slot: AttachmentSlot::Mag,
        name: "Alta velocidad",
        short: "Alta vel.",
        mods: AttachmentMods {
            mag_capacity: 0.75,
            damage: 1.18,
            bullet_speed: 1.28,
            recoil: 1.22,
            ..AttachmentMods::NEUTRAL
        },
        allowed: ALL_WEAPONS,
        plus: &["+18% daño"],
        minus: &["-25% balas"],
    },
    AttachmentSpec {
        id: AttachmentId::MagDrum,
        slot: AttachmentSlot::Mag,
        name: "Tambor",
        short: "Tambor",
        mods: AttachmentMods {
            mag_capacity: 2.0,
            reload: 1.65,
            ads_speed: 0.85,
            ..AttachmentMods::NEUTRAL
        },
        allowed: ALL_WEAPONS,
        plus: &["+100% capacidad"],
        minus: &["recarga +65%"],
    },
    // --- Culata (Stock) ---
    AttachmentSpec {
        id: AttachmentId::StockStandard,
        slot: AttachmentSlot::Stock,
        name: "Culata estándar",
        short: "Estándar",
        mods: AttachmentMods::NEUTRAL,
        allowed: ALL_WEAPONS,
        plus: &[],
        minus: &[],
    },
    AttachmentSpec {
        id: AttachmentId::StockFolding,
        slot: AttachmentSlot::Stock,
        name: "Culata plegable",
        short: "Plegable",
        mods: AttachmentMods { ads_speed: 1.25, recoil: 1.20, ..AttachmentMods::NEUTRAL },
        allowed: ALL_WEAPONS,
        plus: &["ADS +25%"],
        minus: &["retroceso +20%"],
    },
    AttachmentSpec {
        id: AttachmentId::StockTactical,
        slot: AttachmentSlot::Stock,
        name: "Culata táctica",
        short: "Táctica",
        mods: AttachmentMods { recoil: 0.84, ads_speed: 1.08, ..AttachmentMods::NEUTRAL },
        allowed: ALL_WEAPONS,
        plus: &["retroceso -16%", "ADS +8%"],
        minus: &[],
    },
    AttachmentSpec {
        id: AttachmentId::StockHeavy,
        slot: AttachmentSlot::Stock,
        name: "Culata pesada",
        short: "Pesada",
        mods: AttachmentMods { recoil: 0.68, ads_speed: 0.80, ..AttachmentMods::NEUTRAL },
        allowed: ALL_WEAPONS,
        plus: &["retroceso -32%"],
        minus: &["ADS -20%"],
    },
    AttachmentSpec {
        id: AttachmentId::StockSkeleton,
        slot: AttachmentSlot::Stock,
        name: "Culata esqueleto",
        short: "Esqueleto",
        mods: AttachmentMods { ads_speed: 1.32, reload: 0.92, recoil: 1.16, ..AttachmentMods::NEUTRAL },
        allowed: ALL_WEAPONS,
        plus: &["ADS +32%", "recarga -8%"],
        minus: &["retroceso +16%"],
    },
];

/// Accesorios compatibles con un arma y una ranura, en orden de ciclo.
pub fn attachments_for(slot: AttachmentSlot, kind: WeaponKind) -> Vec<AttachmentId> {
    CATALOG
        .iter()
        .filter(|spec| spec.slot == slot && spec.allowed.contains(&kind))
        .map(|spec| spec.id)
        .collect()
}

pub fn compatible(kind: WeaponKind, id: AttachmentId) -> bool {
    id.spec().allowed.contains(&kind)
}

/// Accesorios equipados por arma: índice [`WeaponKind::index`], luego [`AttachmentSlot::index`].
#[derive(Debug, Clone, PartialEq)]
pub struct WeaponLoadout {
    slots: [[AttachmentId; 5]; 4],
}

impl Default for WeaponLoadout {
    fn default() -> Self {
        Self {
            slots: std::array::from_fn(|_| AttachmentSlot::ALL.map(AttachmentId::default_for)),
        }
    }
}

impl WeaponLoadout {
    pub fn get(&self, kind: WeaponKind, slot: AttachmentSlot) -> AttachmentId {
        self.slots[kind.index()][slot.index()]
    }

    /// Cambia un accesorio si es de esa ranura y compatible con el arma.
    pub fn set(&mut self, kind: WeaponKind, slot: AttachmentSlot, id: AttachmentId) -> bool {
        if id.slot() != slot || !compatible(kind, id) {
            return false;
        }
        self.slots[kind.index()][slot.index()] = id;
        true
    }

    /// Pasa al siguiente (o anterior) accesorio compatible de la ranura.
    pub fn cycle(&mut self, kind: WeaponKind, slot: AttachmentSlot, dir: i32) -> Option<AttachmentId> {
        let options = attachments_for(slot, kind);
        if options.is_empty() {
            return None;
        }
        let current = self.get(kind, slot);
        let pos = options.iter().position(|&id| id == current).unwrap_or(0) as i32;
        let next = (pos + dir.signum()).rem_euclid(options.len() as i32) as usize;
        let id = options[next];
        self.slots[kind.index()][slot.index()] = id;
        Some(id)
    }

    /// Siguiente accesorio que se va a previsualizar (sin equiparlo todavía).
    pub fn peek_next(&self, kind: WeaponKind, slot: AttachmentSlot) -> AttachmentId {
        let options = attachments_for(slot, kind);
        if options.is_empty() {
            return self.get(kind, slot);
        }
        let current = self.get(kind, slot);
        let pos = options.iter().position(|&id| id == current).unwrap_or(0);
        options[(pos + 1) % options.len()]
    }

    /// Modificadores combinados de todo lo equipado en el arma.
    pub fn mods_for(&self, kind: WeaponKind) -> AttachmentMods {
        AttachmentSlot::ALL
            .into_iter()
            .map(|slot| self.get(kind, slot).spec().mods)
            .fold(AttachmentMods::NEUTRAL, AttachmentMods::combine)
    }

    /// Modificadores que tendría el arma si se previsualizara `id` en `slot`.
    pub fn mods_preview(&self, kind: WeaponKind, slot: AttachmentSlot, id: AttachmentId) -> AttachmentMods {
        AttachmentSlot::ALL
            .into_iter()
            .map(|s| {
                if s == slot {
                    id.spec().mods
                } else {
                    self.get(kind, s).spec().mods
                }
            })
            .fold(AttachmentMods::NEUTRAL, AttachmentMods::combine)
    }

    pub fn to_json(&self) -> serde_json::Value {
        let mut weapons = serde_json::Map::new();
        for kind in [WeaponKind::Launcher, WeaponKind::Rifle, WeaponKind::Pistol, WeaponKind::Sniper] {
            let mut slots = serde_json::Map::new();
            for slot in AttachmentSlot::ALL {
                slots.insert(slot.key().into(), self.get(kind, slot).key().into());
            }
            weapons.insert(kind.name().into(), serde_json::Value::Object(slots));
        }
        serde_json::Value::Object(weapons)
    }

    /// Lee un guardado; lo que falte o no valga se queda en su valor base.
    pub fn from_json(v: &serde_json::Value) -> Self {
        let mut loadout = Self::default();
        let Some(weapons) = v.as_object() else { return loadout };
        for kind in [WeaponKind::Launcher, WeaponKind::Rifle, WeaponKind::Pistol, WeaponKind::Sniper] {
            let Some(slots) = weapons.get(kind.name()).and_then(|x| x.as_object()) else { continue };
            for slot in AttachmentSlot::ALL {
                let Some(id) = slots
                    .get(slot.key())
                    .and_then(|x| x.as_str())
                    .and_then(AttachmentId::from_key)
                else {
                    continue;
                };
                loadout.set(kind, slot, id);
            }
        }
        loadout
    }
}

/// Capacidad del cargador y reserva al cambiar de cargador: las balas que
/// sobran vuelven a la reserva (no se pierden ni se duplican).
pub fn swap_magazine(mag: u32, reserve: u32, new_capacity: u32) -> (u32, u32) {
    let new_mag = mag.min(new_capacity);
    let excess = mag - new_mag;
    (new_mag, reserve.saturating_add(excess))
}

/// Barras de stats normalizadas (0..1) para la ficha central.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeaponStats {
    pub damage: f32,
    pub cadence: f32,
    pub precision: f32,
    pub handling: f32,
}

pub fn weapon_stats(kind: WeaponKind, mods: AttachmentMods) -> WeaponStats {
    let base = match kind {
        WeaponKind::Launcher => WeaponStats { damage: 0.95, cadence: 0.18, precision: 0.38, handling: 0.28 },
        WeaponKind::Rifle => WeaponStats { damage: 0.46, cadence: 0.76, precision: 0.64, handling: 0.56 },
        WeaponKind::Pistol => WeaponStats { damage: 0.34, cadence: 0.52, precision: 0.50, handling: 0.90 },
        WeaponKind::Sniper => WeaponStats { damage: 0.90, cadence: 0.12, precision: 0.94, handling: 0.22 },
    };
    WeaponStats {
        damage: (base.damage * mods.damage).clamp(0.0, 1.0),
        cadence: (base.cadence / mods.reload.clamp(0.3, 3.0).powf(0.35) * mods.bullet_speed.powf(0.15)).clamp(0.0, 1.0),
        precision: (base.precision * (1.0 / mods.fov.clamp(0.3, 2.0)) * (1.0 / mods.recoil).sqrt()).clamp(0.0, 1.0),
        handling: (base.handling * mods.ads_speed * (1.0 / mods.recoil).powf(0.3)).clamp(0.0, 1.0),
    }
}

/// Línea de comparativa frente al accesorio actual: `plus` = ventaja (cian),
/// `!plus` = desventaja (ámbar).
#[derive(Debug, Clone, PartialEq)]
pub struct DeltaLine {
    pub plus: bool,
    pub text: String,
}

pub fn compare_deltas(current: AttachmentMods, candidate: AttachmentMods) -> Vec<DeltaLine> {
    let mut lines = Vec::new();
    let mut push = |good: bool, label: &str, pct: f32| {
        if pct.abs() < 1.0 {
            return;
        }
        let signed = format!("{}{}%", if pct > 0.0 { "+" } else { "-" }, pct.abs().round() as i32);
        lines.push(DeltaLine { plus: good, text: format!("{label} {signed}") });
    };
    let ratio = |a: f32, b: f32| if b.abs() > 1e-5 { a / b } else { 1.0 };
    let pct = |r: f32| (r - 1.0) * 100.0;

    let capacity = ratio(candidate.mag_capacity, current.mag_capacity);
    push(capacity > 1.0, "CAPACIDAD", pct(capacity));
    let reload = ratio(candidate.reload, current.reload);
    push(reload < 1.0, "RECARGA", pct(reload));
    let damage = ratio(candidate.damage, current.damage);
    push(damage > 1.0, "DAÑO", pct(damage));
    let speed = ratio(candidate.bullet_speed, current.bullet_speed);
    push(speed > 1.0, "VELOCIDAD", pct(speed));
    let recoil = ratio(candidate.recoil, current.recoil);
    push(recoil < 1.0, "RETROCESO", pct(recoil));
    let ads = ratio(candidate.ads_speed, current.ads_speed);
    push(ads > 1.0, "ADS", pct(ads));
    let fov = ratio(candidate.fov, current.fov);
    push(fov < 1.0, "ZOOM", pct(1.0 / fov));
    let noise = ratio(candidate.noise, current.noise);
    push(noise < 1.0, "RUIDO", pct(noise));
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_slots_each_have_five_distinct_attachments() {
        assert_eq!(AttachmentSlot::ALL.len(), 5);
        for slot in AttachmentSlot::ALL {
            for kind in ALL_WEAPONS {
                let opts = attachments_for(slot, *kind);
                assert_eq!(opts.len(), 5, "{slot:?} en {kind:?} debe tener 5 opciones");
            }
        }
        assert_eq!(CATALOG.len(), 25);
    }

    #[test]
    fn modifiers_change_stats_with_real_tradeoffs() {
        let base = AttachmentMods::NEUTRAL;
        let ext = AttachmentId::MagExtended.spec().mods;
        assert!((ext.mag_capacity - 1.5).abs() < 1e-6);
        assert!((ext.reload - 1.3).abs() < 1e-6);
        let drum = AttachmentId::MagDrum.spec().mods;
        assert!((drum.mag_capacity - 2.0).abs() < 1e-6 && drum.reload > 1.5);
        let scope8 = AttachmentId::OpticScope8x.spec().mods;
        assert!(scope8.ads_speed < 0.7 && scope8.fov < 0.5);
        let heavy_stock = AttachmentId::StockHeavy.spec().mods;
        assert!(heavy_stock.recoil < 0.75 && heavy_stock.ads_speed < 0.9);
        let long_barrel = AttachmentId::BarrelLong.spec().mods;
        assert!(long_barrel.bullet_speed > 1.25 && long_barrel.damage > 1.05);
        let suppressor = AttachmentId::MuzzleSuppressor.spec().mods;
        assert!(suppressor.noise < 0.5 && suppressor.damage < 1.0);
        let both = base.combine(ext).combine(AttachmentId::OpticRedDot.spec().mods);
        assert!((both.mag_capacity - 1.5).abs() < 1e-6 && (both.ads_speed - 1.35).abs() < 1e-6);
    }

    #[test]
    fn hot_swap_magazine_returns_excess_to_reserve_without_losing_rounds() {
        let (mag, reserve) = swap_magazine(12, 48, 9);
        assert_eq!((mag, reserve), (9, 51));
        assert_eq!(mag + reserve, 12 + 48);
        let (mag, reserve) = swap_magazine(5, 20, 18);
        assert_eq!((mag, reserve), (5, 20));
        assert_eq!(swap_magazine(0, 30, 18), (0, 30));
    }

    #[test]
    fn loadout_json_roundtrip_and_legacy_compat() {
        let mut loadout = WeaponLoadout::default();
        loadout.set(WeaponKind::Rifle, AttachmentSlot::Optic, AttachmentId::OpticScope8x);
        loadout.set(WeaponKind::Pistol, AttachmentSlot::Mag, AttachmentId::MagDrum);
        loadout.set(WeaponKind::Sniper, AttachmentSlot::Barrel, AttachmentId::BarrelLong);
        loadout.set(WeaponKind::Rifle, AttachmentSlot::Stock, AttachmentId::StockHeavy);
        loadout.set(WeaponKind::Rifle, AttachmentSlot::Muzzle, AttachmentId::MuzzleBrake);
        let json = loadout.to_json();
        assert_eq!(WeaponLoadout::from_json(&json), loadout);

        // Guardado antiguo con clave legacy `optic_scope` y `grip`.
        let legacy = WeaponLoadout::from_json(&serde_json::json!({
            "rifle": { "optic": "optic_scope", "grip": "grip_standard", "mag": "mag_fast" },
        }));
        assert_eq!(legacy.get(WeaponKind::Rifle, AttachmentSlot::Optic), AttachmentId::OpticScope4x);
        assert_eq!(legacy.get(WeaponKind::Rifle, AttachmentSlot::Mag), AttachmentId::MagFast);
        assert_eq!(legacy.get(WeaponKind::Rifle, AttachmentSlot::Stock), AttachmentId::StockStandard);
    }
}

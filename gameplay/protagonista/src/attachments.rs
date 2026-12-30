//! Accesorios de armas: mirilla, cargador, boca y empuñadura, con ventajas y
//! desventajas reales aplicadas al arma y a la mira. Lógica pura, sin ventana.
//!
//! Cada arma lleva su [`WeaponLoadout`] (un accesorio por ranura). Las ranuras
//! activas en v1 son [`AttachmentSlot::Optic`] y [`AttachmentSlot::Mag`]; boca
//! y empuñadura ya están en el modelo de datos para cuando se activen.

use crate::weapon::WeaponKind;

/// Ranura de accesorio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttachmentSlot {
    Optic,
    Mag,
    Muzzle,
    Grip,
}

impl AttachmentSlot {
    pub const ALL: [AttachmentSlot; 4] = [Self::Optic, Self::Mag, Self::Muzzle, Self::Grip];
    /// Las que se pueden cambiar en v1.
    pub const ACTIVE_V1: [AttachmentSlot; 2] = [Self::Optic, Self::Mag];

    pub fn index(self) -> usize {
        match self {
            Self::Optic => 0,
            Self::Mag => 1,
            Self::Muzzle => 2,
            Self::Grip => 3,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Optic => "optic",
            Self::Mag => "mag",
            Self::Muzzle => "muzzle",
            Self::Grip => "grip",
        }
    }

    pub fn from_key(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|slot| slot.key() == s)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Optic => "Mirilla",
            Self::Mag => "Cargador",
            Self::Muzzle => "Boca",
            Self::Grip => "Empuñadura",
        }
    }

    pub fn active_v1(self) -> bool {
        matches!(self, Self::Optic | Self::Mag)
    }
}

/// Accesorio concreto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttachmentId {
    OpticStandard,
    OpticRedDot,
    OpticScope,
    MagStandard,
    MagExtended,
    MagFast,
    MagHighVelocity,
    MuzzleStandard,
    MuzzleSuppressor,
    MuzzleCompensator,
    GripStandard,
}

impl AttachmentId {
    pub fn key(self) -> &'static str {
        match self {
            Self::OpticStandard => "optic_standard",
            Self::OpticRedDot => "optic_red_dot",
            Self::OpticScope => "optic_scope",
            Self::MagStandard => "mag_standard",
            Self::MagExtended => "mag_extended",
            Self::MagFast => "mag_fast",
            Self::MagHighVelocity => "mag_high_velocity",
            Self::MuzzleStandard => "muzzle_standard",
            Self::MuzzleSuppressor => "muzzle_suppressor",
            Self::MuzzleCompensator => "muzzle_compensator",
            Self::GripStandard => "grip_standard",
        }
    }

    pub fn from_key(s: &str) -> Option<Self> {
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
            AttachmentSlot::Mag => Self::MagStandard,
            AttachmentSlot::Muzzle => Self::MuzzleStandard,
            AttachmentSlot::Grip => Self::GripStandard,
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
        Self {
            mag_capacity: 1.0,
            reload: 1.0,
            damage: 1.0,
            bullet_speed: 1.0,
            recoil: 1.0,
            ads_speed: 1.0,
            fov: 1.0,
            noise: 1.0,
        }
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
    /// Armas que lo admiten.
    pub allowed: &'static [WeaponKind],
    pub plus: &'static [&'static str],
    pub minus: &'static [&'static str],
}

const PISTOL_RIFLE_SNIPER: &[WeaponKind] = &[WeaponKind::Pistol, WeaponKind::Rifle, WeaponKind::Sniper];
const ALL_WEAPONS: &[WeaponKind] = &[WeaponKind::Launcher, WeaponKind::Rifle, WeaponKind::Pistol, WeaponKind::Sniper];

/// Catálogo extensible de accesorios.
pub const CATALOG: &[AttachmentSpec] = &[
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
        name: "Punto rojo / Holo",
        short: "Punto rojo",
        mods: AttachmentMods { ads_speed: 1.35, fov: 1.18, ..AttachmentMods::NEUTRAL },
        allowed: PISTOL_RIFLE_SNIPER,
        plus: &["ADS más rápido", "visión despejada"],
        minus: &["menos zoom"],
    },
    AttachmentSpec {
        id: AttachmentId::OpticScope,
        slot: AttachmentSlot::Optic,
        name: "Visor 4× / 8×",
        short: "Visor 4×",
        mods: AttachmentMods { ads_speed: 0.68, fov: 0.58, ..AttachmentMods::NEUTRAL },
        allowed: &[WeaponKind::Rifle, WeaponKind::Sniper],
        plus: &["zoom largo", "más precisión"],
        minus: &["ADS más lento", "menor FOV"],
    },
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
        allowed: PISTOL_RIFLE_SNIPER,
        plus: &["+50% capacidad"],
        minus: &["recarga +30% más lenta"],
    },
    AttachmentSpec {
        id: AttachmentId::MagFast,
        slot: AttachmentSlot::Mag,
        name: "Cargador rápido / táctico",
        short: "Rápido",
        mods: AttachmentMods { mag_capacity: 0.75, reload: 0.70, ..AttachmentMods::NEUTRAL },
        allowed: PISTOL_RIFLE_SNIPER,
        plus: &["recarga -30% más rápida"],
        minus: &["-25% capacidad"],
    },
    AttachmentSpec {
        id: AttachmentId::MagHighVelocity,
        slot: AttachmentSlot::Mag,
        name: "Cargador alta velocidad",
        short: "Alta vel.",
        mods: AttachmentMods {
            mag_capacity: 0.75,
            damage: 1.15,
            bullet_speed: 1.25,
            recoil: 1.25,
            ..AttachmentMods::NEUTRAL
        },
        allowed: PISTOL_RIFLE_SNIPER,
        plus: &["+15% daño", "+25% velocidad de bala"],
        minus: &["-25% balas", "+25% retroceso"],
    },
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
        allowed: PISTOL_RIFLE_SNIPER,
        plus: &["menos ruido"],
        minus: &["menor velocidad / daño"],
    },
    AttachmentSpec {
        id: AttachmentId::MuzzleCompensator,
        slot: AttachmentSlot::Muzzle,
        name: "Compensador",
        short: "Compensador",
        mods: AttachmentMods { recoil: 0.75, noise: 1.35, ..AttachmentMods::NEUTRAL },
        allowed: PISTOL_RIFLE_SNIPER,
        plus: &["menos retroceso"],
        minus: &["más ruido"],
    },
    AttachmentSpec {
        id: AttachmentId::GripStandard,
        slot: AttachmentSlot::Grip,
        name: "Empuñadura estándar",
        short: "Estándar",
        mods: AttachmentMods::NEUTRAL,
        allowed: ALL_WEAPONS,
        plus: &[],
        minus: &[],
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
    slots: [[AttachmentId; 4]; 4],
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
    fn modifiers_change_stats_with_real_tradeoffs() {
        let base = AttachmentMods::NEUTRAL;
        let ext = AttachmentId::MagExtended.spec().mods;
        assert!((ext.mag_capacity - 1.5).abs() < 1e-6);
        assert!((ext.reload - 1.3).abs() < 1e-6);
        let fast = AttachmentId::MagFast.spec().mods;
        assert!((fast.mag_capacity - 0.75).abs() < 1e-6 && (fast.reload - 0.70).abs() < 1e-6);
        let hv = AttachmentId::MagHighVelocity.spec().mods;
        assert!(hv.damage > 1.0 && hv.bullet_speed > 1.0 && hv.recoil > 1.0 && hv.mag_capacity < 1.0);

        let red_dot = AttachmentId::OpticRedDot.spec().mods;
        assert!(red_dot.ads_speed > 1.0 && red_dot.fov > 1.0);
        let scope = AttachmentId::OpticScope.spec().mods;
        assert!(scope.ads_speed < 1.0 && scope.fov < 1.0);
        let suppressor = AttachmentId::MuzzleSuppressor.spec().mods;
        assert!(suppressor.noise < 1.0 && suppressor.bullet_speed < 1.0 && suppressor.damage < 1.0);
        let compensator = AttachmentId::MuzzleCompensator.spec().mods;
        assert!(compensator.recoil < 1.0 && compensator.noise > 1.0);

        // Combinar multiplica.
        let both = base.combine(ext).combine(red_dot);
        assert!((both.mag_capacity - 1.5).abs() < 1e-6 && (both.ads_speed - 1.35).abs() < 1e-6);

        // Los modificadores se aplican de verdad al arma y a la mira.
        let rifle = WeaponKind::Rifle;
        let standard = AttachmentMods::NEUTRAL;
        let ext = AttachmentId::MagExtended.spec().mods;
        let fast = AttachmentId::MagFast.spec().mods;
        assert_eq!(rifle.magazine_with(standard), 30);
        assert_eq!(rifle.magazine_with(ext), 45);
        assert_eq!(rifle.magazine_with(fast), 23);
        assert!((rifle.reload_s_with(ext) - rifle.reload_s() * 1.3).abs() < 1e-5);
        assert!(rifle.reload_s_with(fast) < rifle.reload_s());
        let hv = AttachmentId::MagHighVelocity.spec().mods;
        assert!((rifle.ballistics_with(hv).2 - rifle.ballistics_with(standard).2 * 1.25).abs() < 1e-3);
        assert!(rifle.bullet_damage_with(hv).unwrap() > rifle.bullet_damage_with(standard).unwrap());

        let sniper = WeaponKind::Sniper;
        let base_scope = sniper.scope_spec().unwrap();
        let scoped = sniper.scope_spec_with(AttachmentId::OpticScope.spec().mods).unwrap();
        let red_dot = sniper.scope_spec_with(AttachmentId::OpticRedDot.spec().mods).unwrap();
        assert!(scoped.narrow_fov_deg < base_scope.narrow_fov_deg);
        assert!(red_dot.narrow_fov_deg > base_scope.narrow_fov_deg);

        // Las barras cambian con los accesorios.
        let kind = WeaponKind::Rifle;
        let none = weapon_stats(kind, AttachmentMods::NEUTRAL);
        let with_hv = weapon_stats(kind, AttachmentId::MagHighVelocity.spec().mods);
        assert!(with_hv.damage > none.damage);
        assert!(with_hv.handling < none.handling);
        let with_scope = weapon_stats(kind, AttachmentId::OpticScope.spec().mods);
        assert!(with_scope.precision > none.precision && with_scope.handling < none.handling);
    }

    #[test]
    fn hot_swap_magazine_returns_excess_to_reserve_without_losing_rounds() {
        // Cargador de 12 con 12 balas -> cargador rápido de capacidad 9: 3 vuelven.
        let (mag, reserve) = swap_magazine(12, 48, 9);
        assert_eq!((mag, reserve), (9, 51));
        assert_eq!(mag + reserve, 12 + 48);
        // Cambiar a uno más grande no recorta ni repone balas.
        let (mag, reserve) = swap_magazine(5, 20, 18);
        assert_eq!((mag, reserve), (5, 20));
        assert_eq!(mag + reserve, 25);
        // Vacío sigue vacío.
        assert_eq!(swap_magazine(0, 30, 18), (0, 30));
        // Nunca negativo.
        assert_eq!(swap_magazine(2, 0, 1), (1, 1));
    }

    #[test]
    fn compatibility_by_weapon_is_validated() {
        let mut loadout = WeaponLoadout::default();
        assert!(loadout.set(WeaponKind::Rifle, AttachmentSlot::Optic, AttachmentId::OpticScope));
        assert!(!loadout.set(WeaponKind::Pistol, AttachmentSlot::Optic, AttachmentId::OpticScope));
        assert!(!loadout.set(WeaponKind::Launcher, AttachmentSlot::Mag, AttachmentId::MagExtended));
        assert!(!loadout.set(WeaponKind::Launcher, AttachmentSlot::Muzzle, AttachmentId::MuzzleSuppressor));
        // Ranura equivocada.
        assert!(!loadout.set(WeaponKind::Rifle, AttachmentSlot::Mag, AttachmentId::OpticRedDot));
        assert!(loadout.set(WeaponKind::Pistol, AttachmentSlot::Optic, AttachmentId::OpticRedDot));
        assert!(loadout.set(WeaponKind::Sniper, AttachmentSlot::Optic, AttachmentId::OpticScope));
        assert!(loadout.set(WeaponKind::Rifle, AttachmentSlot::Muzzle, AttachmentId::MuzzleCompensator));
        // La pistola no admite visor de francotirador y el lanzamisiles solo el estándar.
        let p = attachments_for(AttachmentSlot::Optic, WeaponKind::Pistol);
        assert!(p.contains(&AttachmentId::OpticStandard) && p.contains(&AttachmentId::OpticRedDot));
        assert!(!p.contains(&AttachmentId::OpticScope));
        let l = attachments_for(AttachmentSlot::Mag, WeaponKind::Launcher);
        assert_eq!(l, vec![AttachmentId::MagStandard]);

        // Mods combinados de lo equipado.
        assert!(loadout.set(WeaponKind::Rifle, AttachmentSlot::Mag, AttachmentId::MagExtended));
        let mods = loadout.mods_for(WeaponKind::Rifle);
        assert!((mods.fov - 0.58).abs() < 1e-6 && (mods.mag_capacity - 1.5).abs() < 1e-6);
    }

    #[test]
    fn cycling_wraps_and_preview_matches_next() {
        let mut loadout = WeaponLoadout::default();
        let kind = WeaponKind::Rifle;
        let start = loadout.get(kind, AttachmentSlot::Mag);
        assert_eq!(start, AttachmentId::MagStandard);
        assert_eq!(loadout.peek_next(kind, AttachmentSlot::Mag), AttachmentId::MagExtended);
        assert_eq!(loadout.cycle(kind, AttachmentSlot::Mag, 1), Some(AttachmentId::MagExtended));
        assert_eq!(loadout.cycle(kind, AttachmentSlot::Grip, 1), Some(AttachmentId::GripStandard));
        assert_eq!(loadout.cycle(kind, AttachmentSlot::Optic, 1), Some(AttachmentId::OpticRedDot));
        assert_eq!(loadout.cycle(kind, AttachmentSlot::Optic, -1), Some(AttachmentId::OpticStandard));
    }

    #[test]
    fn deltas_compare_candidate_against_current() {
        let none = AttachmentMods::NEUTRAL;
        let ext = AttachmentId::MagExtended.spec().mods;
        let lines = compare_deltas(none, ext);
        let plus: Vec<_> = lines.iter().filter(|l| l.plus).map(|l| l.text.as_str()).collect();
        let minus: Vec<_> = lines.iter().filter(|l| !l.plus).map(|l| l.text.as_str()).collect();
        assert!(plus.iter().any(|t| t.contains("CAPACIDAD +50%")), "{plus:?}");
        assert!(minus.iter().any(|t| t.contains("RECARGA +30%")), "{minus:?}");
        assert!(compare_deltas(none, none).is_empty());
        let red = AttachmentId::OpticRedDot.spec().mods;
        let v = compare_deltas(none, red);
        assert!(v.iter().any(|l| l.plus && l.text.contains("ADS +35%")));
        assert!(v.iter().any(|l| !l.plus && l.text.contains("ZOOM -15%")));
    }

    #[test]
    fn loadout_json_roundtrip_and_garbage_defaults() {
        let mut loadout = WeaponLoadout::default();
        loadout.set(WeaponKind::Rifle, AttachmentSlot::Optic, AttachmentId::OpticScope);
        loadout.set(WeaponKind::Pistol, AttachmentSlot::Mag, AttachmentId::MagFast);
        loadout.set(WeaponKind::Sniper, AttachmentSlot::Muzzle, AttachmentId::MuzzleSuppressor);
        let json = loadout.to_json();
        assert_eq!(WeaponLoadout::from_json(&json), loadout);
        // Basura, ranuras incompatibles o claves raras se ignoran sin romper.
        let old = WeaponLoadout::from_json(&serde_json::json!({}));
        assert_eq!(old, WeaponLoadout::default());
        let junk = WeaponLoadout::from_json(&serde_json::json!({
            "rifle": { "optic": "optic_nonexistente", "mag": "mag_fast" },
            "pistol": { "optic": "optic_scope" },
        }));
        assert_eq!(junk.get(WeaponKind::Rifle, AttachmentSlot::Mag), AttachmentId::MagFast);
        assert_eq!(junk.get(WeaponKind::Pistol, AttachmentSlot::Optic), AttachmentId::OpticStandard);
    }
}

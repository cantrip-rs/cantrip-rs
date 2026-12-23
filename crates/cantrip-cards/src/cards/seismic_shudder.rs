use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::damage_each_creature_without_flying::<1>),
    ..oracle::SEISMIC_SHUDDER
};

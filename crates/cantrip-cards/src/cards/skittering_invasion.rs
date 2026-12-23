use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create five 0/1 colorless Eldrazi Spawn creature tokens. They have "Sacrifice this token: Add {C}."" (`tokens::create_eldrazi_spawns`,
/// CR 111.1): all five at once, under the spell's controller. It is an Eldrazi spell with no creature on it: a kindred sorcery (CR 308.1).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_eldrazi_spawns::<5>),
    ..oracle::SKITTERING_INVASION
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];

use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::destroy_creatures_with_mana_value_at_most::<3>),
    ..oracle::RITUAL_OF_SOOT
};

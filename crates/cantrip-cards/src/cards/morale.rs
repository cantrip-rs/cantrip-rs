use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::attacking_creatures_get_until_end_of_turn::<1, 1>),
    ..oracle::MORALE
};

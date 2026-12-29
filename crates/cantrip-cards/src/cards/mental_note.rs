use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::you_mill_then_draw::<2, 1>),
    ..oracle::MENTAL_NOTE
};

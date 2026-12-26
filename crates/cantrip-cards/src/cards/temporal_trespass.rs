use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::take_an_extra_turn_and_exile_this),
    ..oracle::TEMPORAL_TRESPASS
};

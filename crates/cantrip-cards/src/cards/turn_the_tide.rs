use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures your opponents control get -2/-0 until end of turn."
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_your_opponents_control_get::<-2, 0>),
    ..oracle::TURN_THE_TIDE
};

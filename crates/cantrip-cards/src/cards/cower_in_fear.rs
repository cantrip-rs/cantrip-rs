use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures your opponents control get -1/-1 until end of turn."
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_your_opponents_control_get::<-1, -1>),
    ..oracle::COWER_IN_FEAR
};

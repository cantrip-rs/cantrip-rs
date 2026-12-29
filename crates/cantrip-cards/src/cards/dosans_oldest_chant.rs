use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You gain 6 life. Draw a card." (CR 119.3)
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::gain_life_then_draw::<6, 1>),
    ..oracle::DOSANS_OLDEST_CHANT
};

use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "All creatures get +2/-2 until end of turn." (CR 611.2c): every creature on the battlefield as it resolves, whoever controls
/// it; one with toughness 2 or less dies, and none that enter later are changed.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::all_creatures_get::<2, -2>),
    ..oracle::ROLLICK_OF_ABANDON
};

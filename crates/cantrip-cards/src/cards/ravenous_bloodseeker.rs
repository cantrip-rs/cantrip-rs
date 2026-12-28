use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Discard a card: This creature gets +2/-2 until end of turn." (CR 613.4c, 118.3)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard_cards(1),
        effects::this_gets::<2, -2>,
        "Discard a card: This creature gets +2/-2 until end of turn.",
    )],
    ..oracle::RAVENOUS_BLOODSEEKER
};

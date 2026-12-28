use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Discard a card: This creature gains first strike until end of turn." (CR 702.7a, 118.3)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard_cards(1),
        effects::this_gains_first_strike,
        "Discard a card: This creature gains first strike until end of turn.",
    )],
    ..oracle::PATROL_HOUND
};

use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Discard a card: This creature gains flying until end of turn." (CR 702.9a, 118.3)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard_cards(1),
        effects::this_gains_flying,
        "Discard a card: This creature gains flying until end of turn.",
    )],
    ..oracle::OLIVIAS_DRAGOON
};

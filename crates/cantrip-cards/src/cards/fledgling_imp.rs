use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{B}, Discard a card: This creature gains flying until end of turn." (CR 702.9a, 118.3)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}").and(discard_cards(1)),
        effects::this_gains_flying,
        "{B}, Discard a card: This creature gains flying until end of turn.",
    )],
    ..oracle::FLEDGLING_IMP
};

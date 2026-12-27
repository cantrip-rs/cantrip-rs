use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Discard a card: This creature gains protection from the color of your choice until end of turn." (CR 602.2, 701.9, 702.16a): the
/// discard is the cost, and the color is chosen as the ability resolves. First strike is a keyword taken from the card data.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard_cards(1),
        effects::this_creature_gains_protection_from_chosen_color,
        "Discard a card: This creature gains protection from the color of your choice until end of turn.",
    )],
    ..oracle::RESILIENT_WANDERER
};

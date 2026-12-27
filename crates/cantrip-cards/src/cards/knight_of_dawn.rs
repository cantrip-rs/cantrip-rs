use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{W}{W}: This creature gains protection from the color of your choice until end of turn." (CR 702.16a, CR 608.2d): the color is
/// chosen as the ability resolves. First strike is a keyword taken from the card data.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}{W}"),
        effects::this_creature_gains_protection_from_chosen_color,
        "{W}{W}: This creature gains protection from the color of your choice until end of turn.",
    )],
    ..oracle::KNIGHT_OF_DAWN
};

use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{1}{G}, {T}, Discard a card: Creatures you control get +1/+1 and gain trample until end of turn." (CR 611.2c, 702.19)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{G}, {T}").and(discard_cards(1)),
        effects::creatures_you_control_get_and_gain::<1, 1, { Keywords::of(&[Keyword::Trample]).0 }>,
        "{1}{G}, {T}, Discard a card: Creatures you control get +1/+1 and gain trample until end of turn.",
    )],
    ..oracle::STAMPEDE_DRIVER
};

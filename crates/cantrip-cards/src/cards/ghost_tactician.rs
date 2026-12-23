use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{W}, {T}, Discard a card: Creatures you control get +1/+0 until end of turn." (CR 611.2c, 701.9a)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}, {T}").and(discard_cards(1)),
        effects::creatures_you_control_get::<1, 0>,
        "{W}, {T}, Discard a card: Creatures you control get +1/+0 until end of turn.",
    )],
    ..oracle::GHOST_TACTICIAN
};

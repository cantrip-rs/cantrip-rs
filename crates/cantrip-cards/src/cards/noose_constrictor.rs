use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Discard a card: This creature gets +1/+1 until end of turn." (CR 613.4c, 118.3). Reach is printed on the oracle card.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard_cards(1),
        effects::this_gets::<1, 1>,
        "Discard a card: This creature gets +1/+1 until end of turn.",
    )],
    ..oracle::NOOSE_CONSTRICTOR
};

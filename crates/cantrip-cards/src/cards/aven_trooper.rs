use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{2}{W}, Discard a card: This creature gets +1/+2 until end of turn." (CR 602.2, 118.3). Flying is printed on the oracle.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{W}").and(discard_cards(1)),
        effects::this_gets::<1, 2>,
        "{2}{W}, Discard a card: This creature gets +1/+2 until end of turn.",
    )],
    ..oracle::AVEN_TROOPER
};

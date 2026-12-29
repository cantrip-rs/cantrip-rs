use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::PEGASUS];

/// "{2}, Discard a card: Create a 1/1 white Pegasus creature token with flying" (CR 602.2, 111.1): the controller gets one, the
/// two mana and the discard already paid.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(discard_cards(1)),
        tokens::create_a_pegasus,
        "{2}, Discard a card: Create a 1/1 white Pegasus creature token with flying.",
    )],
    ..oracle::PEGASUS_REFUGE
};

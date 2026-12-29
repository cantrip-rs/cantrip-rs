use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}").and(TAP).and(discard_cards(1)),
        tokens::create_human_soldiers::<1>,
        "{1}{W}, {T}, Discard a card: Create a 1/1 white Human Soldier creature token.",
    )],
    ..oracle::THRABEN_STANDARD_BEARER
};

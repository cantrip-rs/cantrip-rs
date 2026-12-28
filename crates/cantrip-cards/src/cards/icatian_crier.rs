use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}").and(TAP).and(discard_cards(1)),
        tokens::create_white_citizens::<2>,
        "{1}{W}, {T}, Discard a card: Create two 1/1 white Citizen creature tokens.",
    )],
    ..oracle::ICATIAN_CRIER
};

pub static EXTRA: &[&CardDef] = &[&tokens::CITIZEN_1_1_WHITE];

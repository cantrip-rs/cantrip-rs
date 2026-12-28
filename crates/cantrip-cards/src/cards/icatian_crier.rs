use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create two 1/1 white Citizen creature tokens" (CR 701.7a): both at once.
fn create_two_citizens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::CITIZEN_1_1_WHITE, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}").and(TAP).and(discard_cards(1)),
        create_two_citizens,
        "{1}{W}, {T}, Discard a card: Create two 1/1 white Citizen creature tokens.",
    )],
    ..oracle::ICATIAN_CRIER
};

pub static EXTRA: &[&CardDef] = &[&tokens::CITIZEN_1_1_WHITE];

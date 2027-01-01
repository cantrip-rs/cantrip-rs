use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create two 1/1 blue and red Elemental creature tokens" (CR 111.2), both in one event.
fn create_two_elementals(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELEMENTAL_1_1_BLUE_RED, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_two_elementals), ..oracle::RALS_REINFORCEMENTS };

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_1_1_BLUE_RED];

use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a 4/4 blue and red Elemental creature token." (CR 111.2) Lesson is a spell type with no rules of its own.
fn create_an_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELEMENTAL_4_4_BLUE_RED, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_an_elemental), ..oracle::ELEMENTAL_SUMMONING };

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_4_4_BLUE_RED];

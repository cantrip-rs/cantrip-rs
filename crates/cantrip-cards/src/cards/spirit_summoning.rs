use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a 3/2 red and white Spirit creature token."
fn spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SPIRIT_3_2_RED_WHITE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], spirit), ..oracle::SPIRIT_SUMMONING };

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_3_2_RED_WHITE];

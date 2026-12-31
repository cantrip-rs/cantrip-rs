use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a 2/1 white and black Inkling creature token with flying." (CR 111.1, 701.7): `tokens::INKLING_2_1` is that token.
fn create_an_inkling(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::INKLING_2_1, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_an_inkling), ..oracle::INKLING_SUMMONING };

pub static EXTRA: &[&CardDef] = &[&tokens::INKLING_2_1];

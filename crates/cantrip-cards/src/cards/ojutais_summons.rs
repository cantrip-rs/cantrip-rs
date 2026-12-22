use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a 2/2 blue Djinn Monk creature token with flying." (CR 111.1, 111.4).
fn create_a_djinn_monk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::DJINN_MONK, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_a_djinn_monk), rebound: true, ..oracle::OJUTAIS_SUMMONS };

pub static EXTRA: &[&CardDef] = &[&tokens::DJINN_MONK];

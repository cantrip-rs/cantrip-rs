use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create two 1/1 colorless Myr artifact creature tokens." (CR 111.1, 701.7a): both at once, under the spell's controller.
fn create_two_myr(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::MYR, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_two_myr), ..oracle::MASTERS_CALL };

pub static EXTRA: &[&CardDef] = &[&tokens::MYR];

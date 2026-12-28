use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create X 1/1 white Soldier creature tokens with lifelink." (CR 111.1, 107.3a): X is the value announced as it was cast
/// (convoke is in the JSON, CR 702.51), and the tokens are made at once.
fn create_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SOLDIER_LIFELINK, item.x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_soldiers), ..oracle::MARCH_OF_THE_MULTITUDES };

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_LIFELINK];

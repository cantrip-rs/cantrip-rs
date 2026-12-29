use cantrip_api::*;
use cantrip_mechanics::tokens::{self, PEGASUS};
use cantrip_oracle as oracle;

/// "Create X 1/1 white Pegasus creature tokens with flying, where X is your life total." (CR 111.1, 608.2h, 107.1b): the life
/// total is read as the spell resolves, all the tokens are made at once, and a total of 0 or less makes none.
fn create_pegasi(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let life = g.state().player(item.controller).life.max(0) as u32;
    tokens::create(g, item.controller, &PEGASUS, life)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_pegasi), ..oracle::STORM_HERD };

pub static EXTRA: &[&CardDef] = &[&PEGASUS];

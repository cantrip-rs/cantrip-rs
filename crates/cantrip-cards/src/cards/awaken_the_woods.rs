use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create X 1/1 green Forest Dryad land creature tokens." X is the number chosen, not the mana actually spent (CR 107.3a),
/// and the tokens are created together, as one event (CR 701.7a).
fn create_dryads(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::FOREST_DRYAD, item.x as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_dryads), ..oracle::AWAKEN_THE_WOODS };

pub static EXTRA: &[&CardDef] = &[&tokens::FOREST_DRYAD];

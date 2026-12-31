use cantrip_api::*;
use cantrip_mechanics::{hand, targets};
use cantrip_oracle as oracle;

/// "Target opponent reveals their hand. You choose a nonland card from it and exile that card." (CR 701.20a, 701.13a, 608.2b)
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    hand::exile_chosen_nonland_from_revealed_hand(g, item, opponent)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], effect), ..oracle::CASTIGATE };

use cantrip_api::*;
use cantrip_mechanics::{sacrifice_chosen, targets};
use cantrip_oracle as oracle;

/// "Target opponent sacrifices a creature of their choice with flying." (CR 701.21a, 608.2b)
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    sacrifice_chosen(g, opponent, item.object, 1, |chars| chars.is(CardType::Creature) && chars.keywords.has(Keyword::Flying))?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], effect), ..oracle::RUN_AFOUL };

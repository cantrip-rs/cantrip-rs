use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "You may have each opponent lose 1 life" (CR 608.2d): one choice for all of them, made as the ability resolves (its ruling).
fn may_have_each_opponent_lose_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
        effects::each_opponent_loses_1_life(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::SPELL_YOU_CAST_DURING_AN_OPPONENTS_TURN,
        may_have_each_opponent_lose_1_life,
        "Whenever you cast a spell during an opponent's turn, you may have each opponent lose 1 life.",
    )],
    ..oracle::FAERIE_TAUNTINGS
};

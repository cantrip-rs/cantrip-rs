use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, processors, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may put a card an opponent owns from exile into that player's graveyard. If you do, each
/// opponent discards a card" (CR 603.6a, 608.2c): the shared processor (`processors::may_process_a_card`), then the shared
/// each-opponent discard.
fn process_then_each_opponent_discards_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if processors::may_process_a_card(g, item)? {
        effects::each_opponent_discards_a_card(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        process_then_each_opponent_discards_a_card,
        "When this creature enters, you may put a card an opponent owns from exile into that player's graveyard. If you do, each opponent discards a card.",
    )],
    ..oracle::MIND_RAKER
};

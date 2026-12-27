use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, processors, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may put a card an opponent owns from exile into that player's graveyard. If you do, return
/// target creature to its owner's hand" (CR 603.6a, 608.2c): the shared processor (`processors::may_process_a_card`), then the
/// targeted return. The target is chosen as the trigger goes on the stack (CR 603.3d).
fn process_then_return_target_creature_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if processors::may_process_a_card(g, item)? {
        effects::return_first_target_to_hand(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        process_then_return_target_creature_to_hand,
        "When this creature enters, you may put a card an opponent owns from exile into that player's graveyard. If you do, return target creature to its owner's hand.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::MURK_STRIDER
};

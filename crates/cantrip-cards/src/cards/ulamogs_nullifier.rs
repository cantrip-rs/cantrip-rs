use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, processors, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You may put two cards your opponents own from exile into their owners' graveyards. If you do, counter target spell." (CR 608.2d,
/// 701.6a): the spell is chosen as the ability is put on the stack.
fn may_process_two_cards_to_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if processors::may_process_cards(g, item, 2)? {
        effects::counter_first_target(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        THIS_ENTERS,
        may_process_two_cards_to_counter,
        "When this creature enters, you may put two cards your opponents own from exile into their owners' graveyards. If you do, counter target spell.",
    )
    .targets(&[targets::SPELL])],
    ..oracle::ULAMOGS_NULLIFIER
};

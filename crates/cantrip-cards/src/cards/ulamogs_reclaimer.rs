use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, processors, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You may put a card an opponent owns from exile into that player's graveyard. If you do, return target instant or sorcery card from
/// your graveyard to your hand." (CR 608.2d): the card to return is chosen as the ability is put on the stack.
fn may_process_a_card_to_return_a_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if processors::may_process_a_card(g, item)? {
        effects::return_first_target_to_hand(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        THIS_ENTERS,
        may_process_a_card_to_return_a_spell,
        "When this creature enters, you may put a card an opponent owns from exile into that player's graveyard. If you do, return target instant or sorcery card from your graveyard to your hand.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD])],
    ..oracle::ULAMOGS_RECLAIMER
};

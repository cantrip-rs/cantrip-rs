use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets, triggers};
use cantrip_oracle as oracle;

/// "You may exile a creature card from your graveyard. If you do, exile target artifact or enchantment an opponent controls." (CR 603.3d,
/// 608.2d, 118.12): the target is chosen as the ability goes on the stack, the card as it resolves, and nothing is asked with the target
/// illegal (CR 608.2b).
fn exile_a_card_to_exile_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let cards: Vec<ObjectId> = g.state().graveyard_cards(you).filter(|&card| g.chars(card).is(CardType::Creature)).collect();
    let chosen = choose::select(g, you, item.object, Purpose::Exile, cards, select::cards(select::up_to(1)).called("creature card"))?;
    if chosen.is_empty() {
        return Ok(());
    }
    g.exile_all(&chosen);
    g.end_sentence();
    g.exile(permanent);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exile_a_card_to_exile_it,
        "When this creature enters, you may exile a creature card from your graveyard. If you do, exile target artifact or enchantment an opponent controls.",
    )
    .targets(&[targets::ARTIFACT_OR_ENCHANTMENT_AN_OPPONENT_CONTROLS])],
    ..oracle::MASKED_VANDAL
};

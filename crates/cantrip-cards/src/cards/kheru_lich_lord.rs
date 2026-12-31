use cantrip_api::*;
use cantrip_mechanics::{delayed, library, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "ReturnToBattlefield",
    "pay {cost}?",
    "If you do, return a creature card at random from your graveyard to the battlefield",
    "Pay {cost}",
    "Don't pay",
);

/// "You may pay {2}{B}. If you do, return a creature card at random from your graveyard to the battlefield. ..." (CR 118.12, 603.7c,
/// 614.1a, 400.7): the payment and the card are decided as this resolves, so a creature card put into the graveyard in response,
/// Kheru Lich Lord itself too, may be the one. It gains the three keywords for as long as it is on the battlefield; the delayed exile
/// and the replacement are the effect's own, not abilities of the creature.
fn return_a_creature_card_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !g.may_pay(g.item_asker(item, you), item.object, cost("{2}{B}"), &PAY)? {
        return Ok(());
    }
    let creatures: Vec<ObjectId> = g.state().graveyard_cards(you).filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let Some(card) = library::random_of(g, &creatures) else { return Ok(()) };
    let returned = g.put_onto_battlefield(card, you, false)?;
    if !g.is_on_battlefield(returned) {
        return Ok(());
    }
    let keywords = Keywords::of(&[Keyword::Flying, Keyword::Trample, Keyword::Haste]);
    g.add_effect(item.object, returned, EffectKind::AddKeywords(keywords), Duration::Indefinite);
    g.exile_on_leave(returned);
    delayed::at_your_next_end_step_about(g, item, 0, &[returned]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        return_a_creature_card_at_random,
        "At the beginning of your upkeep, you may pay {2}{B}. If you do, return a creature card at random from your graveyard to the battlefield. It gains flying, trample, and haste. Exile that card at the beginning of your next end step. If it would leave the battlefield, exile it instead of putting it anywhere else.",
    )],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile that card at the beginning of your next end step.")],
    ..oracle::KHERU_LICH_LORD
};

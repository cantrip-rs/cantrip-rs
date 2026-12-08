use cantrip_api::*;
use cantrip_mechanics::each_discards_cards;
use cantrip_mechanics::targets::{self, card_in_graveyard};
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// "Each opponent discards two cards and loses 2 life." (CR 701.9, 101.4, 119.3, 608.2c): the opponents choose in turn order from the
/// active player (one with fewer than two cards discards what they have) and the cards are discarded together; then, as the
/// sentence's second instruction, every opponent loses the life together, whether or not they could discard.
fn discard_and_lose_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    each_discards_cards(g, &opponents, item.object, 2)?;
    g.each_opponent_loses_life(item.controller, 2);
    Ok(())
}

/// "Target non-Dragon creature card from a graveyard" (CR 115.1, 404.1): a creature card in any player's graveyard that is not a
/// Dragon there; "Dragon" is a word of the ability's text, read through its words (CR 612).
fn non_dragon_creature_card_in_a_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let dragon = q.words(asker.source).subtype(Subtype::Dragon);
    card_in_graveyard(q, t, &[CardType::Creature]) && matches!(t, Target::Object(id) if !q.chars(id).has_subtype(dragon))
}

/// "Put target non-Dragon creature card from a graveyard onto the battlefield under your control. You lose 2 life." (CR 110.2a, 119.3,
/// 608.2c): the card enters under the ability's controller. With its only target no longer legal the ability does not resolve at
/// all (CR 608.2b), so no life is lost.
fn reanimate_and_lose_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_onto_battlefield(card, item.controller, false)?;
    g.lose_life(item.controller, 2);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(discard_and_lose_life, "Each opponent discards two cards and loses 2 life."),
    mode(reanimate_and_lose_life, "Put target non-Dragon creature card from a graveyard onto the battlefield under your control. You lose 2 life.")
        .targets(&[target(non_dragon_creature_card_in_a_graveyard)]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        THIS_DIES,
        &MODAL,
        "When this creature dies, choose one \u{2014} Each opponent discards two cards and loses 2 life; or put target non-Dragon creature card from a graveyard onto the battlefield under your control. You lose 2 life.",
    )],
    ..oracle::JUNJI_THE_MIDNIGHT_SKY
};

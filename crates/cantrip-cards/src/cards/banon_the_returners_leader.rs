use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "Pray - Once during each of your turns, you may cast a creature spell from among cards in your graveyard that were put there from
/// anywhere other than the battlefield this turn" (CR 601.3, 604): a permission for the card's own costs (`GrantedWay::permission`),
/// for a creature card that arrived this turn from a hand, a library, the stack or exile and has not moved since (CR 400.7). A cast by
/// it this turn uses it up.
fn pray(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    let chars = q.chars(card);
    if player != asker.controller || q.state().turn.active != player || !chars.is(CardType::Creature) || history::permission_used_this_turn(q, asker) {
        return None;
    }
    let (from, _) = history::put_into_graveyard_this_turn(q, card)?;
    (from != Zone::BATTLEFIELD).then(|| Cost::mana(q.card(chars.card).cost))
}

/// "You may pay {1} and discard a card. If you do, draw a card" (CR 118.12): both are one cost, paid whole or not at all, so nothing is
/// offered with an empty hand or without the mana.
fn pay_and_discard_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_to_draw(g, item, cost("{1}").and(discard_cards(1)))
}

pub static CARD: CardDef = CardDef {
    granted_ways: &[GrantedWay {
        text: "Pray \u{2014} Once during each of your turns, you may cast a creature spell from among cards in your graveyard that were put there from anywhere other than the battlefield this turn.",
        cost: pray,
        permission: true,
        ..GrantedWay::CAST
    }],
    abilities: &[triggered(triggers::YOU_ATTACK, pay_and_discard_to_draw, "Whenever you attack, you may pay {1} and discard a card. If you do, draw a card.")],
    ..oracle::BANON_THE_RETURNERS_LEADER
};

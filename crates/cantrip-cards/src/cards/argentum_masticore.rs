use cantrip_api::*;
use cantrip_mechanics::{effects, hand, protection, targets};
use cantrip_oracle as oracle;

const DISCARD: Question = Question::new("Pay", "discard a card?", "If you don't, sacrifice {subject} if you control it", "Discard a card", "Don't discard")
    .no_default();

/// "At the beginning of your upkeep, sacrifice this creature unless you discard a card. When you discard a card this way, ..."
/// (CR 118.12a, 603.12, 701.9a): the card discarded to pay is the one the reflexive ability is about.
fn upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let before = g.history().head() as usize;
    if !g.may_pay(g.item_asker(item, you), item.object, discard_cards(1), &DISCARD)? {
        return effects::sacrifice_self(g, item);
    }
    let card = g.history().all()[before..].iter().rev().find_map(|r| match r.event {
        Event::Discarded { player, card, .. } if player == you => Some(card),
        _ => None,
    });
    if let Some(card) = card {
        g.reflexive_trigger(item.object, you, AbilityRef::delayed(item.ability.card, 0), Target::Object(card));
    }
    Ok(())
}

/// "Target nonland permanent an opponent controls with mana value less than or equal to the mana value of the discarded card"
/// (CR 202.3, 608.2h): the card where it went; undefined, unrevealed in a hidden zone (CR 701.9c), its mana value is 0 (CR 107.2).
fn nonland_permanent_no_costlier_than_the_discarded_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(card) = q.event_subject() else { return false };
    let most = if hand::discarded_chars(q, card).is_some() { q.mana_value(card) } else { 0 };
    (targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.mana_value(id) <= most)
}

pub static CARD: CardDef = CardDef {
    statics: &[protection::from_multicolored("Protection from multicolored")],
    abilities: &[triggered(
        cantrip_mechanics::triggers::YOUR_UPKEEP,
        upkeep,
        "At the beginning of your upkeep, sacrifice this creature unless you discard a card.",
    )],
    delayed: &[delayed_trigger(
        effects::destroy_first_target,
        "When you discard a card this way, destroy target nonland permanent an opponent controls with mana value less than or equal to the mana value of the discarded card.",
    )
    .targets(&[target(nonland_permanent_no_costlier_than_the_discarded_card)])],
    ..oracle::ARGENTUM_MASTICORE
};

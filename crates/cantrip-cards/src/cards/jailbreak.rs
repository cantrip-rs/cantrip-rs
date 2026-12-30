use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Permanent card in an opponent's graveyard" (CR 110.4a, 404.2).
fn permanent_card_in_an_opponents_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    let zone = q.obj(id).zone;
    q.state().opponents(asker.controller).any(|p| zone == Zone::graveyard(p)) && targets::is_permanent_card(&q.chars(id))
}

/// "Permanent card with equal or lesser mana value from your graveyard" (CR 202.3): measured against the permanent that entered,
/// as it is or last was on the battlefield (CR 608.2h).
fn permanent_card_costing_no_more_than_that_permanent(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(entered) = q.event_subject() else { return false };
    targets::permanent_card_in_your_graveyard_with_mana_value_at_most(q, asker, t, q.mana_value(entered))
}

/// The second target is chosen only once the first card has entered, and never if it doesn't (the ruling): the ability triggers as
/// it enters (CR 603.12).
fn break_out(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let owner = g.obj(card).owner;
    if let Some(&entered) = g.put_all_onto_battlefield(&[(card, owner)])?.first() {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::Object(entered));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(permanent_card_in_an_opponents_graveyard)], break_out),
    delayed: &[delayed_trigger(
        effects::return_targets_to_battlefield,
        "When that permanent enters, return up to one target permanent card with equal or lesser mana value from your graveyard to the battlefield.",
    )
    .targets(&[up_to_one(permanent_card_costing_no_more_than_that_permanent)])],
    ..oracle::JAILBREAK
};

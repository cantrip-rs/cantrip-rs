use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another creature you control with flying dies" (CR 700.4, 603.10a, 700.7): this creature whatever it
/// is as it dies, or a creature that had flying as it last was on the battlefield, under the controller it last had; the trigger is
/// about that permanent as it last existed (its mana value, `StackItem::subject`).
fn this_or_another_flying_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::ThisOrAnother, event, |q, old| {
        let c = q.chars(old);
        c.is(CardType::Creature) && c.has(Keyword::Flying)
    })?;
    if q.controller(old) == me.controller { Fired::about(Target::Object(old)) } else { None }
}

/// "Another target creature card with lesser mana value from your graveyard" (CR 115.1, 202.3): a creature card in your
/// graveyard whose mana value is less than that of the creature that died, as it last existed. "Another" excludes the card the
/// dying source became (CR 400.7): a copy's mana value (CR 707.2) can exceed that of its own card, so "lesser" does not.
fn creature_card_with_lesser_mana_value_in_your_graveyard(q: &dyn Query, me: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, me, t, &[CardType::Creature])
        && matches!(t, Target::Object(id) if !q.found_all_after_move(me.source).contains(&id))
        && matches!((t, q.event_subject()), (Target::Object(id), Target::Object(dead)) if q.mana_value(id) < q.mana_value(dead))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_another_flying_creature_you_control_dies),
        effects::return_first_target_to_battlefield,
        "Whenever this creature or another creature you control with flying dies, return another target creature card with lesser mana value from your graveyard to the battlefield.",
    )
    .targets(&[target(creature_card_with_lesser_mana_value_in_your_graveyard)])],
    ..oracle::JACKDAW_SAVIOR
};

use cantrip_api::*;
use cantrip_mechanics::effects::ask_may_enter;
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

const RETURN: Question = Question::new(
    "ReturnToBattlefield",
    "return the targeted creature card to the battlefield tapped?",
    "You can do this only once each turn",
    "Return it",
    "Leave it",
);

/// "Whenever you sacrifice a creature ... Do this only once each turn." (CR 603.2h, 603.10a): a creature of yours a sacrifice moved, as
/// it was when it left, unless this ability has already returned a card this turn. The trigger is about that creature.
fn you_sacrifice_a_creature_and_have_not_returned(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if done_this_turn(q, me) {
        return None;
    }
    let dead = triggers::sacrificed_by(q, me.controller, event)?;
    if q.chars(dead).is(CardType::Creature) { Fired::about(Target::Object(dead)) } else { None }
}

/// "Target creature card with lesser mana value from your graveyard" (CR 115.1, 202.3): less than the sacrificed creature's as it last
/// existed, judged again as the ability resolves (CR 608.2b).
fn creature_card_with_lesser_mana_value(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!((t, q.event_subject()), (Target::Object(card), Target::Object(dead)) if q.mana_value(card) < q.mana_value(dead))
}

/// "You may return [it] to the battlefield tapped. Do this only once each turn." (CR 603.2h, 603.5): another instance resolving after one
/// has been chosen this turn does nothing; the choice is noted as it is made.
fn may_return_tapped_once_each_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if g.history().done_by(item) || !ask_may_enter(g, item.controller, item.object, &[(card, item.controller)], Purpose::Ask(&RETURN))? {
        return Ok(());
    }
    g.note_done(item);
    g.put_onto_battlefield(card, item.controller, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, you_sacrifice_a_creature_and_have_not_returned),
        may_return_tapped_once_each_turn,
        "Whenever you sacrifice a creature, you may return target creature card with lesser mana value from your graveyard to the battlefield tapped. Do this only once each turn.",
    )
    .targets(&[target(creature_card_with_lesser_mana_value)])],
    ..oracle::RIVETEERS_ASCENDANCY
};

use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{copy, delayed, effects, targets};
use cantrip_oracle as oracle;

/// "Another target nontoken creature" (CR 115.1, 111.1): a nontoken creature on the battlefield other than the source.
fn another_nontoken_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if id != asker.source) && (targets::NONTOKEN_CREATURE.filter)(q, asker, t)
}

/// "You may exile another target nontoken creature. If you do, this creature becomes a copy of that creature until end of turn.
/// Return the exiled card to the battlefield under its owner's control at the beginning of the next end step." (CR 707.2, 608.2d,
/// 603.7, 611.2c): the choice is asked as the ability resolves, and only a creature still there is exiled. The copiable values are
/// taken before it moves (CR 608.2h); the copy happens only if the card was exiled, and the return is delayed ability 0 about
/// every card exiled, more than one for a merged permanent (CR 731.3c).
fn exile_it_and_become_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if !effects::ask_may_this_card(g, item, Purpose::Optional)? {
        return Ok(());
    }
    let values = g.copiable_values(creature);
    let exiled: Vec<ObjectId> = g.exile_all(&[creature]).into_iter().filter(|&c| g.obj(c).zone.is(ZoneKind::Exile)).collect();
    if exiled.is_empty() {
        return Ok(());
    }
    copy::become_copies(g, item.object, &[item.object], values, values, Duration::EndOfTurn);
    delayed::at_next_end_step_about(g, item, 0, &exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        exile_it_and_become_a_copy,
        "Whenever this creature attacks, you may exile another target nontoken creature. If you do, this creature becomes a copy of that creature until end of turn. Return the exiled card to the battlefield under its owner's control at the beginning of the next end step.",
    )
    .targets(&[target(another_nontoken_creature)])],
    delayed: &[delayed_trigger(
        delayed::return_subject_to_battlefield,
        "Return the exiled card to the battlefield under its owner's control at the beginning of the next end step.",
    )],
    ..oracle::IDENTITY_THIEF
};

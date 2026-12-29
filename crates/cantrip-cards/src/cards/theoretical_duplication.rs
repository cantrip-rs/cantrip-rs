use cantrip_api::*;
use cantrip_mechanics::delayed;
use cantrip_oracle as oracle;

/// "Whenever a nontoken creature an opponent controls enters" (CR 603.6a, 603.7b): "opponent" is of the player who cast
/// this, the creature as it entered.
fn a_nontoken_creature_of_an_opponent_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield)
                && !q.obj(*new).token
                && q.chars(*new).is(CardType::Creature)
                && q.state().opponents(me.controller).any(|opponent| opponent == q.controller(*new)) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "create a token that's a copy of that creature" (CR 707.2, 608.2h): under your control, as it is or last was.
fn copy_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    g.create_token_copies(creature, item.controller, 1)?;
    Ok(())
}

/// The whole spell sets up the delayed triggered ability, until the turn ends (CR 603.7b).
fn watch_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], watch_this_turn),
    delayed: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_nontoken_creature_of_an_opponent_enters),
        copy_that_creature,
        "Whenever a nontoken creature an opponent controls enters this turn, create a token that's a copy of that creature.",
    )],
    ..oracle::THEORETICAL_DUPLICATION
};

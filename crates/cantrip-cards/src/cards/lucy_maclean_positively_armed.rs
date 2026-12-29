use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

const ASK: Question = Question::new("CopyToken", "have the target player create a copy of the token?", "You draw a card if an opponent creates it  ·  only once each turn", "Copy it", "Don't");

/// "Whenever a token enters" (CR 603.6a): any token, under anybody's control, about it. Not at all once its controller has chosen to have
/// one copied with this ability this turn (CR 603.2h).
fn a_token_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.obj(*new).token && !done_this_turn(q, me) => Fired::about(Target::Object(*new)),
        _ => None,
    }
}

/// "Target player other than its controller" (CR 115.1, 109.5): the token's controller now, or as it last was on the battlefield (CR
/// 608.2h), asked as the target is chosen and again as this resolves (CR 608.2b).
fn player_other_than_its_controller(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!((t, q.event_subject().object()), (Target::Player(p), Some(token)) if q.controller(token) != p)
}

/// "You may have target player other than its controller create a token that's a copy of it, then you draw a card if an opponent created a
/// token this way. Do this only once each turn." (CR 603.2h, 707.2, 111.2): spent only by a yes; an ability already on the stack by then
/// does nothing. The card is drawn when a token was really created, by an opponent of this ability's controller.
fn may_have_them_create_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(player), Some(token)) = (targets::player(g, item, 0), item.subject.object()) else { return Ok(()) };
    if g.history().done_by(item) || !ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    g.note_done(item);
    let values = g.copiable_values(token);
    let created = g.create_token_copies_of(values, player, 1)?;
    g.end_sentence();
    if created.iter().any(|&copy| g.state().opponents(item.controller).any(|p| p == g.obj(copy).owner)) {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_token_enters),
        may_have_them_create_a_copy,
        "Golden Rule \u{2014} Whenever a token enters, you may have target player other than its controller create a token that's a copy of it, then you draw a card if an opponent created a token this way. Do this only once each turn.",
    )
    .targets(&[target(player_other_than_its_controller)])],
    ..oracle::LUCY_MACLEAN_POSITIVELY_ARMED
};

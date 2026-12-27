use cantrip_api::*;
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::lands::{ask_may_search_for_a_plains_tapped, search_for_a_plains_tapped};
use cantrip_oracle as oracle;

/// "Whenever one or more lands enter under an opponent's control without being played" (CR 603.2c, 603.6a, 305.1): a land that enters
/// other than as a land someone plays, from a hand or by a permission to play it from elsewhere (CR 305.2). Not at all once its
/// controller has done the "do this only once each turn" (CR 603.2h).
fn an_opponents_land_enters_unplayed(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, reason, .. }
            if to.is(ZoneKind::Battlefield)
                && *reason != ZoneReason::PlayLand
                && q.chars(*new).is(CardType::Land)
                && q.state().opponents(me.controller).any(|opponent| opponent == q.controller(*new))
                && !done_this_turn(q, me) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "You may search ... Do this only once each turn" (CR 603.2h): choosing to search uses the turn up, a "no" does not, and an ability that
/// waited while another one searched does nothing.
fn may_search_once_each_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.history().done_by(item) && ask_may_search_for_a_plains_tapped(g, item)? {
        g.note_done(item);
        search_for_a_plains_tapped(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, an_opponents_land_enters_unplayed),
        may_search_once_each_turn,
        "Mold Earth \u{2014} Whenever one or more lands enter under an opponent's control without being played, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle. Do this only once each turn.",
    )
    .once_per_batch()],
    ..oracle::DEEP_GNOME_TERRAMANCER
};

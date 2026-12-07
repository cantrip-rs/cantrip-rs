use cantrip_api::*;
use cantrip_mechanics::select::{basic_land_of_type, up_to};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{hand, library, lands_you_control};
use cantrip_oracle as oracle;

/// "Up to two basic Plains cards": a card with the basic supertype and the Plains type, read through this card's words (CR 612),
/// either of which may be left unfound (CR 701.23b).
const TWO_BASIC_PLAINS: Selection = Selection::of(up_to(2), &[basic_land_of_type(Subtype::Plains)]).called("basic Plains");

/// "When this artifact enters, search your library for up to two basic Plains cards, reveal them, put them into your hand, then
/// shuffle." (CR 701.23, 701.23b, 701.20, 701.24a).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, TWO_BASIC_PLAINS, true)?;
    Ok(())
}

/// "If that player controls more lands than you" (CR 603.4, 109.4): lands read through the layers, `that` the player the land
/// entered under.
fn controls_more_lands(q: &dyn Query, that: PlayerId, you: PlayerId) -> bool {
    lands_you_control(q, that) > lands_you_control(q, you)
}

/// "Whenever a land an opponent controls enters, if that player controls more lands than you" (CR 603.2, 603.4): a land under
/// another player's control as it entered, by any means, and that player controls more lands than this ability's controller
/// once it has. The ability is about that player (`Fired::about`), for the check again as it resolves.
fn opponents_land_enters_and_they_control_more_lands(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.controller(*new) != me.controller && q.chars(*new).is(CardType::Land) =>
        {
            let that = q.controller(*new);
            controls_more_lands(q, that, me.controller).then(|| Fired::about(Target::Player(that))).flatten()
        }
        _ => None,
    }
}

/// "You may put a land card from your hand onto the battlefield." (CR 608.2d, 305.4), after the intervening "if" is checked again
/// as the ability resolves (CR 603.4): when that player no longer controls more lands than you, it does nothing - no question is
/// asked. The condition names the player the land entered under, which only the ability's subject holds, so the check is made
/// here as well as in the trigger. Putting a land onto the battlefield is not playing it (CR 305.4).
fn may_put_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(that) = item.subject.player() else { return Ok(()) };
    if !controls_more_lands(g, that, item.controller) {
        return Ok(());
    }
    hand::may_put_onto_battlefield(g, item.controller, item.object, |chars| chars.is(CardType::Land))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, search, "When this artifact enters, search your library for up to two basic Plains cards, reveal them, put them into your hand, then shuffle."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, opponents_land_enters_and_they_control_more_lands),
            may_put_a_land,
            "Whenever a land an opponent controls enters, if that player controls more lands than you, you may put a land card from your hand onto the battlefield.",
        ),
    ],
    ..oracle::ARCHAEOMANCERS_MAP
};

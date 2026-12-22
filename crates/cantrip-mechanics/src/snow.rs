//! Snow permanents and cards (CR 205.4g): the snow supertype read through the layers, on the permanents a player controls and on
//! the cards of a library.
use cantrip_api::*;

use crate::library;
use crate::select::{self, Selection, up_to};

/// "The number of snow permanents you control" (CR 205.4g): the permanents `player` controls that are snow as it is asked, whatever
/// else they are. Skred, Dead of Winter, Conifer Wurm and Blizzard Brawl print it.
pub fn permanents_you_control(q: &dyn Query, player: PlayerId) -> i32 {
    q.permanents_of(player).into_iter().filter(|&id| q.chars(id).supertypes.snow).count() as i32
}

/// "Activate only if you control four or more snow permanents" (CR 602.5b, 205.4g), an ability's `condition`. Rimewind Taskmage,
/// Rimewind Cryomancer and Heidar, Rimewind Master print it.
pub fn four_or_more_snow_permanents(q: &dyn Query, asker: &Asker) -> bool {
    permanents_you_control(q, asker.controller) >= 4
}

/// "You control another snow permanent" (CR 205.4g, 109.5): a snow permanent the source's controller controls that is not the source.
/// Blizzard Strix's intervening "if" and Winter's Rest's "as long as" print it.
pub fn another_snow_permanent_you_control(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| id != asker.source && q.chars(id).supertypes.snow)
}

/// "Whenever another snow permanent you control enters" (CR 603.6a, 205.4g): a permanent that is snow as it is on the battlefield,
/// under the control of the source's controller and not the source. Use with `when_asked(EventMask::ZONE_CHANGE, ..)`. Iceberg
/// Cancrix and Marit Lage's Slumber print it.
pub fn another_snow_permanent_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && new != me.source && q.controller(new) == me.controller && q.chars(new).supertypes.snow =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

fn snow_land(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Land) && q.chars(card).supertypes.snow)
}

/// "A snow land card" to search for (CR 701.23, 205.4g): one card, which may be left unfound (CR 701.23b). Into the North and
/// Spirit of the Aldergard print it.
pub const SNOW_LAND_CARD: Selection = Selection::of(up_to(1), &[select::part(&(snow_land as SelectFn), 0, "")]).called("snow land");

const REVEAL_SNOW_CARD: Question = Question::new(
    "RevealSnowCardToHand",
    "reveal it and put it into your hand?",
    "Only a snow card is. If you don't, the card stays on top of your library",
    "Reveal it",
    "Don't",
);

/// "Look at the top card of your library. If it's a snow card, you may reveal it and put it into your hand" (CR 701.20a, 205.4g):
/// the card is looked at whatever it is, and one that is not snow, or is not revealed, stays on top. Frost Augur and Scrying
/// Sheets print it.
pub fn look_at_top_snow_card_may_take(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_may_take(g, item, &REVEAL_SNOW_CARD, |g, top| g.chars(top).supertypes.snow)?;
    Ok(())
}

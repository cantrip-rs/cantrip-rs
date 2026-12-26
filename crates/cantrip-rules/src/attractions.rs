//! Attractions (CR 718): opening one (CR 701.51), rolling to visit them (CR 701.52) and the Astrotorium card back that keeps
//! their cards out of hands, libraries and graveyards (CR 718.6, `replace::Origin::Astrotorium`). A player's Attraction deck
//! (CR 718.2) is the part of the command zone `Zone::attraction_deck` holds, set apart from their deck as the game begins
//! (`Game::new`); their junkyard (CR 718.6a) is the Attraction cards they own among the command zone's objects.

use cantrip_api::*;

use crate::{Cx, R, layers, merge, ops, phasing};

/// Whether `object` is a card with an Astrotorium card back (CR 718.6), whatever it has become: not a token, nor a copy of a
/// card, and of a merged permanent the topmost component, whose move the permanent's own is (CR 731.3; `ops` sends the
/// others on).
pub(crate) fn card_back(cx: &Cx, object: ObjectId) -> bool {
    let obj = cx.s().obj(object);
    let (card, token) = match merge::components(cx, object).and_then(|all| all.into_iter().find(|c| c.top)) {
        Some(top) => (top.card, top.token),
        None => (obj.card, obj.token || obj.card_copy),
    };
    !token && cx.card(card).attraction_lights != 0
}

/// `player` opens an Attraction (CR 701.51b): the top card of their Attraction deck, turned face up, is put onto the
/// battlefield under their control. The permanent; none without a card in the deck (CR 701.51a), or if it entered no
/// battlefield.
pub fn open(cx: &mut Cx, player: PlayerId) -> R<Option<ObjectId>> {
    if cx.s().player(player).lost {
        return Ok(None);
    }
    let Some(&top) = cx.s().zone(Zone::attraction_deck(player)).first() else { return Ok(None) };
    let opened = ops::put_onto_battlefield(cx, &[(top, player, false)], ZoneReason::Other)?;
    Ok(opened.first().copied())
}

/// The Attractions `player` controls, each with the numbers lit up on it (CR 718.1): those of the card whose printed values it
/// has, so a copy has the copied card's.
fn attractions(cx: &Cx, player: PlayerId) -> Vec<(ObjectId, u8)> {
    let mut found = Vec::new();
    for &id in cx.s().battlefield() {
        if cx.s().obj(id).controller != player {
            continue;
        }
        let chars = layers::chars(cx.cards(), cx.s(), &cx.g.log, id);
        if chars.has_subtype(Subtype::Attraction) {
            found.push((id, cx.card(chars.card).attraction_lights));
        }
    }
    found
}

/// `player` rolls to visit their Attractions (CR 701.52a): they roll a six-sided die, and each Attraction they control with
/// that number lit up is visited, which its visit ability triggers on (CR 702.159a).
pub fn roll_to_visit(cx: &mut Cx, player: PlayerId) {
    if cx.s().player(player).lost {
        return;
    }
    let result = cantrip_api::Game::roll_die(cx, player, 6).result;
    let mut events = vec![Event::RolledToVisit { player, result }];
    if (1..=6).contains(&result) {
        let visited = attractions(cx, player).into_iter().filter(|&(_, lights)| lights & (1 << (result - 1)) != 0);
        events.extend(visited.map(|(permanent, _)| Event::AttractionVisited { player, permanent }));
    }
    cx.emit_batch(&events, None);
    if result <= LOW_ROLL {
        phasing::phase_in_on_visit_roll(cx, player);
    }
}

/// "A 3 or less" rolled to visit (Ferris Wheel).
const LOW_ROLL: i32 = 3;

/// `Game::phase_out_until_visit_roll`: the roll it waits for may have come between the visit and the ability resolving (another
/// effect's roll to visit), and then the permanent doesn't phase out (CR 610.4c).
pub fn phase_out_until_visit_roll(cx: &mut Cx, permanent: ObjectId, item: &StackItem) {
    // From the visit it triggered on, not a later one of the same Attraction, whose ability is another.
    let mut since = cx.history().all().iter().skip(item.data[0] as usize);
    since.find(|r| matches!(r.event, Event::AttractionVisited { permanent, .. } if permanent == item.object));
    let rolled = since.any(|r| matches!(r.event, Event::RolledToVisit { player, result } if player == item.controller && result <= LOW_ROLL));
    if !rolled {
        phasing::phase_out_until_visit_roll(cx, permanent, item.controller);
    }
}

/// As a player's precombat main phase begins, immediately after the lore counters are placed, that player rolls to visit their
/// Attractions if they control any (CR 718.4, 703.4g, 505.5): a turn-based action that doesn't use the stack.
pub fn as_main_phase_begins(cx: &mut Cx) {
    let active = cx.s().turn.active;
    if !attractions(cx, active).is_empty() {
        roll_to_visit(cx, active);
    }
}

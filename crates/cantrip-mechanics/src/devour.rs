//! Devour (CR 702.82a), a static ability: "As this object enters, you may sacrifice any number of [permanents of a kind]. This
//! permanent enters with N +1/+1 counters on it for each permanent sacrificed this way." It is a replacement effect of the
//! entry (CR 614.12, 614.1c), so the sacrifice is made as it enters, before it is on the battlefield, and it can't devour
//! itself. Devour land (CR 702.82c; Famished Worldsire's ruling, 2025-07-25) is the same with lands in place of creatures; "you may choose
//! not to sacrifice any".
//!
//! A card lists `creatures::<N>`, `lands::<N>`, `artifacts::<N>` or `food::<N>` as its `enters`. The count of what was
//! sacrificed is what the player's permanents lost: one that a replacement keeps from being sacrificed is not counted (CR
//! 702.82a: "sacrificed this way").

use crate::{choose, select};
use cantrip_api::*;

/// Devour land N: the player chooses any number of the lands they control, none included, and sacrifices them together; the
/// permanent enters with N +1/+1 counters for each land actually sacrificed.
pub fn lands<const N: i32>(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let devoured = sacrifice_as_it_enters(g, entering, select::land_cards(select::ANY_NUMBER))?;
    entering.counters[CounterKind::PlusOne as usize] += N * devoured;
    Ok(())
}

/// Devour N (CR 702.82a): "As this creature enters, you may sacrifice any number of creatures. It enters with N times that many +1/+1
/// counters on it." Bloodspore Thrinax, Skullmulcher and Marrow Chomper print it.
pub fn creatures<const N: i32>(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let devoured = sacrifice_as_it_enters(g, entering, select::creature_cards(select::ANY_NUMBER))?;
    entering.counters[CounterKind::PlusOne as usize] += N * devoured;
    Ok(())
}

/// Devour artifact N (CR 702.82c): `creatures` with artifacts in place of creatures. Caprichrome prints it.
pub fn artifacts<const N: i32>(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let devoured = sacrifice_as_it_enters(g, entering, select::artifact_cards(select::ANY_NUMBER))?;
    entering.counters[CounterKind::PlusOne as usize] += N * devoured;
    Ok(())
}

/// Devour Food N (CR 702.82c): `creatures` with Foods in place of creatures. Feasting Hobbit prints it.
pub fn food<const N: i32>(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let devoured = sacrifice_as_it_enters(g, entering, FOOD_CARDS)?;
    entering.counters[CounterKind::PlusOne as usize] += N * devoured;
    Ok(())
}

const FOOD_CARDS: select::Selection = select::Selection::of(select::ANY_NUMBER, &[select::subtype_card(Subtype::Food)]).called("Food");

/// The sacrifice of a devour, for the number of counters to be worked out from: the controller of the entering permanent chooses any
/// number of the permanents they control that `rule` accepts, none included, and sacrifices them together; how many were sacrificed.
/// They are recorded as the permanent's entry sacrifices (`Game::sacrifice_as_enters`), which `devoured` reads. Thromok the
/// Insatiable, whose N is this number itself, calls it.
pub fn sacrifice_as_it_enters(g: &mut dyn Game, entering: &Entering, rule: select::Selection) -> Result<i32, Suspend> {
    let you = entering.controller;
    let permanents = g.permanents_of(you);
    let chosen = choose::select(g, you, entering.object, Purpose::Sacrifice, permanents, rule)?;
    if chosen.is_empty() {
        return Ok(0);
    }
    Ok(g.sacrifice_as_enters(entering, you, &chosen).count() as i32)
}

/// How many permanents the source of `item` devoured (CR 702.82b): those sacrificed for its devour ability as it entered, however many
/// counters that gave it, and also once it has left the battlefield (CR 608.2h). Marrow Chomper, Skullmulcher and Tar Fiend read it.
pub fn devoured(q: &dyn Query, item: &StackItem) -> u32 {
    q.history().sacrificed_as_entered(q.state(), q.linked(item)).count() as u32
}

/// `devoured`, of the permanents that had `subtype` as they last existed on the battlefield. Voracious Dragon counts Goblins.
pub fn devoured_subtype(q: &dyn Query, item: &StackItem, subtype: Subtype) -> u32 {
    q.history().sacrificed_as_entered(q.state(), q.linked(item)).filter(|row| row.subtypes.has(subtype)).count() as u32
}

/// "If it devoured a creature" (CR 702.82b), for a static ability: whether `source` itself sacrificed a creature for devour as it
/// entered, whatever card it was then (Hellkite Hatchling's ruling, 2009-02-01: a creature that becomes a copy of the Hatchling is
/// asked what that creature devoured).
pub fn devoured_a_creature(q: &dyn LayerQuery, source: ObjectId) -> bool {
    let entered_as = q.history().all().iter().rev().find_map(|r| match r.event {
        Event::EntrySacrifice { entering, text, .. } if entering == source || q.state().obj(entering).became == Some(source) => Some(text),
        _ => None,
    });
    entered_as.is_some_and(|text| {
        let by = Linked { object: source, text, acquired: Acquired::OWN };
        q.history().sacrificed_as_entered(q.state(), by).any(|row| row.types.has(CardType::Creature))
    })
}

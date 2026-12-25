//! Attractions (CR 718), as cards ask about them. The Attraction deck, the roll as the main phase begins (CR 718.4) and the
//! junkyard are the core's (`cantrip_rules::attractions`); here are "open an Attraction", "roll to visit your Attractions", the
//! visit ability itself (CR 702.159) and what a card reads of the Attractions its controller has or has visited.

use cantrip_api::*;

/// "Open an Attraction" (CR 701.51b) for the ability's controller: the top card of their Attraction deck, face up onto the
/// battlefield under their control; nothing with no card left there (CR 701.51a). Deadbeat Attendant, Petting Zookeeper and
/// Quick Fixer print it.
pub fn open_an_attraction(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.open_attraction(item.controller)?;
    Ok(())
}

/// "When this creature enters, open an Attraction" (CR 603.6a, 701.51b): the whole ability. Deadbeat Attendant, Petting
/// Zookeeper, Rad Rascal, Ride Guide, Seasoned Buttoneer and Soul Swindler print it.
pub const THIS_CREATURE_ENTERS_OPEN_AN_ATTRACTION: AbilityDef =
    triggered(crate::triggers::THIS_ENTERS, open_an_attraction, "When this creature enters, open an Attraction.");

/// "Roll to visit your Attractions" (CR 701.52a) for the ability's controller: one six-sided die, and each Attraction they
/// control with that number lit up is visited. With no Attraction the die is rolled all the same. Line Cutter prints it.
pub fn roll_to_visit_your_attractions(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.roll_to_visit_attractions(item.controller);
    Ok(())
}

/// "Whenever you roll to visit your Attractions, if the result is equal to a number that is lit up on this Attraction"
/// (CR 702.159a): this permanent was visited. The trigger event of every visit ability.
pub const THIS_IS_VISITED: Trigger = when(EventMask::ATTRACTION_VISITED, this_is_visited);

fn this_is_visited(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::AttractionVisited { permanent, .. } if *permanent == source => Fired::PLAIN,
        _ => None,
    }
}

/// "Visit \u{2014} [Effect]" (CR 702.159a), an Attraction's triggered ability. `text` is the ability's full text, as printed. A
/// visit ability with targets adds them with `.targets`; one that chooses a mode is `modal_triggered(THIS_IS_VISITED, ..)`.
/// Concession Stand, Bumper Cars and Kiddie Coaster print it.
pub const fn visit(effect: fn(&mut dyn Game, &StackItem) -> Result<(), Suspend>, text: &'static str) -> AbilityDef {
    triggered(THIS_IS_VISITED, effect, text)
}

/// "Claim the prize!" (CR 702.159b): the actions the Attraction's prize ability lists, `prize`, in the order written, and then the
/// prize is claimed, which "whenever you claim the prize of an Attraction" sees (The Most Dangerous Gamer). An Attraction that
/// lists its own sacrifice has left the battlefield by then. Pick-a-Beeble prints it.
pub fn claim_the_prize(g: &mut dyn Game, item: &StackItem, prize: fn(&mut dyn Game, &StackItem) -> Result<(), Suspend>) -> Result<(), Suspend> {
    prize(g, item)?;
    g.prize_claimed(item.controller, item.object);
    Ok(())
}

/// The Attractions `player` has visited this turn (CR 701.52a), each once however often it was visited, and one that has since
/// left the battlefield still among them. Squirrel Squatters counts them.
pub fn visited_this_turn(history: History<'_>, player: PlayerId) -> usize {
    let mut visited: Vec<ObjectId> = history
        .select(EventQuery::kind(EventMask::ATTRACTION_VISITED).this_turn())
        .filter_map(|r| match r.event {
            Event::AttractionVisited { player: by, permanent, .. } if by == player => Some(permanent),
            _ => None,
        })
        .collect();
    visited.sort_unstable();
    visited.dedup();
    visited.len()
}

/// "If you control three or more Attractions" (CR 603.4): an ability's intervening "if", checked as it triggers and again as it
/// resolves. An Attraction is any permanent with that artifact type (CR 205.3g), read through the layers. Discourtesy Clerk
/// prints it.
pub fn you_control_three_or_more(q: &dyn Query, asker: &Asker) -> bool {
    crate::permanents_with_subtype_you_control(q, asker.controller, Subtype::Attraction) >= 3
}

fn attraction_filter(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.is_on_battlefield(id) && q.chars(id).has_subtype(Subtype::Attraction))
}

/// "Target Attraction" (CR 115.1, 718.2), whoever controls it: a permanent on the battlefield with the Attraction artifact type
/// (CR 205.3g), read through the layers. An Attraction in an Attraction deck or a junkyard is not a legal target. Draconian
/// Gate-Bot and Down for Repairs print it.
pub const ATTRACTION: TargetSpec = target(attraction_filter);

//! Bolster N (CR 701.39a): "Choose a creature you control with the least toughness or tied for least toughness among creatures
//! you control. Put N +1/+1 counters on that creature."

use crate::choose;
use cantrip_api::*;

/// `controller` bolsters `n`; nothing happens if they control no creature. Nothing is
/// targeted (CR 115.10a): the choice is made as the effect resolves (CR 608.2d), so a creature with protection or shroud may be
/// the one. Toughness is as the layers leave it then (CR 613.4), a negative one less than 0 (CR 107.1b). A creature that can't
/// have counters put on it is chosen as any other. With one creature of the least toughness there is no choice to ask, and none
/// for bolster 0, which puts no counter on whichever is chosen. "You control" is the player bolstering, who puts the counters
/// (CR 122.6).
/// Dragonscale General and Sandsteppe War Riders bolster a number they count.
pub fn bolster(g: &mut dyn Game, controller: PlayerId, source: ObjectId, n: i32) -> Result<(), Suspend> {
    if n <= 0 {
        return Ok(());
    }
    let creatures: Vec<(ObjectId, i32)> = g
        .permanents_of(controller)
        .into_iter()
        .filter_map(|id| {
            let c = g.chars(id);
            c.toughness.filter(|_| c.is(CardType::Creature)).map(|toughness| (id, toughness))
        })
        .collect();
    let least = creatures.iter().map(|&(_, toughness)| toughness).min();
    let candidates: Vec<ObjectId> = creatures.iter().filter(|&&(_, toughness)| Some(toughness) == least).map(|&(id, _)| id).collect();
    let creature = match candidates.as_slice() {
        [] => return Ok(()),
        [only] => *only,
        // The words are bolster's own, not the card's: a text change to the card leaves them (`Selection::by_rule`).
        _ => {
            let one = Selection::new(Count::Exactly(1)).called("creature with the least toughness").by_rule();
            let purpose = Purpose::PutCounters(CounterKind::PlusOne, n.min(255) as u8);
            match choose::select(g, controller, source, purpose, candidates, one)?.first() {
                Some(&creature) => creature,
                None => return Ok(()),
            }
        }
    };
    g.add_counters_by(controller, creature, CounterKind::PlusOne, n);
    Ok(())
}

/// "Bolster N" as a whole ability or spell effect: the controller of the spell or ability bolsters. Abzan Skycaptain, Cached
/// Defenses and Echoes of the Kin Tree print it with 2, 3 and 1.
pub fn effect<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    bolster(g, item.controller, item.object, N)
}

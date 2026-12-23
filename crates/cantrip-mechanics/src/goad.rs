//! Goad (CR 701.15), a keyword action: until the next turn of the controller of the spell or ability that goads it, the
//! creature is goaded - it attacks each combat if able, and attacks a player other than that controller if able (CR 701.15b),
//! which the core enforces as attackers are declared. Goaded is a designation, neither an ability nor a copiable value: a
//! goaded creature that loses its abilities is still goaded. A card that prints its own duration ("goaded for the rest of the game":
//! Dack Fayden, Helping Hand, Jon Irenicus, Life of the Party) goads for that long instead (`goad_for`). "Enchanted creature is
//! goaded" and other lasting states are the permanent's own (`CardDef::goads`), not a goad that was carried out here.

use cantrip_api::*;

/// `item`'s controller goads `creature` (CR 701.15a): it is goaded until that player's next turn. A creature that player has
/// already goaded is not goaded again (CR 701.15d: no further requirement); another player's goad is a requirement of its own
/// (CR 701.15c).
pub fn goad(g: &mut dyn Game, item: &StackItem, creature: ObjectId) {
    goad_for(g, item, creature, Duration::UntilNextTurnOf(item.controller));
}

/// `item`'s controller goads `creature` for the `duration` the card prints in place of "until your next turn" ("for the rest
/// of the game" is `Duration::Indefinite`, CR 611.2a). The goader is the controller of the spell or ability (CR 701.15b),
/// the effect's controller (`Game::add_effect`), and stays that player whoever later controls its source or the creature. Goading
/// a creature that player has already goaded has no effect (CR 701.15d), whatever either duration.
pub fn goad_for(g: &mut dyn Game, item: &StackItem, creature: ObjectId, duration: Duration) {
    let goader = item.controller;
    if g.state().effects.iter().any(|e| e.affected == creature && e.kind == EffectKind::Goaded && e.controller == goader) {
        return;
    }
    g.add_effect(item.object, creature, EffectKind::Goaded, duration);
}

/// "Goad target creature" (CR 701.15a) as a whole ability or spell effect: the first target, nothing if it is no longer a legal
/// one (CR 608.2b). Taunting Sliver gives Slivers an ability that does it.
pub fn goad_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        goad(g, item, creature);
    }
    Ok(())
}

const GOAD_IT: Question = Question::new(
    "Goad",
    "goad the target creature?",
    "Goad: it attacks each combat if able, and attacks a player other than you if able, until your next turn",
    "Goad it",
    "Don't",
);

/// "You may goad target creature" (CR 701.15a): the choice is made as the ability resolves (CR 608.2d), and the target is the
/// first, if still legal (CR 608.2b). Goblin Racketeer, Coveted Peacock and Jeering Homunculus print it.
pub fn goad_target_creature_if_you_choose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    if crate::effects::ask_may(g, item.controller, item.object, Purpose::Ask(&GOAD_IT))? {
        goad(g, item, creature);
    }
    Ok(())
}

/// "Goad those creatures" (CR 701.15a): each of `creatures` is goaded by `item`'s controller, all in one instruction (CR 608.2c).
/// Taunt from the Rampart, Nelly Borca, Kaima and Agitator Ant goad a set of their own; the functions below name the sets that
/// several cards print.
pub fn goad_each(g: &mut dyn Game, item: &StackItem, creatures: &[ObjectId]) {
    instruction(g, |g| {
        for &creature in creatures {
            goad(g, item, creature);
        }
    });
}

/// "Goad [N] target creatures" (CR 701.15a): each target still legal as the spell or ability resolves (CR 608.2b).
/// Galvanizing Tenor, Coronation of Chaos ("goad them"), Frenzied Gorespawn and Sontaran General (one for each opponent) print it.
pub fn goad_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = crate::targets::legal_objects(g, item);
    goad_each(g, item, &creatures);
    Ok(())
}

/// "Tap [N] target creatures and goad them" (CR 701.26a, 701.15a): each target still legal as the ability resolves (CR 608.2b) is
/// tapped, all together, and goaded; one that is tapped already is goaded all the same. Karazikar, the Eye Tyrant, Killian,
/// Decisive Mentor, Oceanus Dragon and Reverend Mother Jessica print it.
pub fn tap_and_goad_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = crate::targets::legal_objects(g, item);
    g.tap_together(&creatures);
    goad_each(g, item, &creatures);
    Ok(())
}

/// Every creature on the battlefield whose controller is one `whose` names is goaded by `item`'s controller: the set is the one
/// there as the spell or ability resolves (CR 608.2c), and one that comes later is not goaded (CR 611.2c).
fn goad_each_creature_of(g: &mut dyn Game, item: &StackItem, whose: impl Fn(PlayerId) -> bool) {
    let creatures: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Creature) && whose(g.controller(id))).collect();
    goad_each(g, item, &creatures);
}

/// "Goad each creature target player controls" (CR 701.15a): the player is the first target, if still a legal one (CR 608.2b).
/// Geode Rager and Maestros Confluence print it.
pub fn goad_each_creature_target_player_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = crate::targets::player(g, item, 0) {
        goad_each_creature_of(g, item, |controller| controller == player);
    }
    Ok(())
}

/// "Goad each creature that player controls" (CR 701.15a): the player the trigger is about (`StackItem::subject`), who was dealt
/// the damage. Marisi, Breaker of the Coil and Komainu Battle Armor print it.
pub fn goad_each_creature_that_player_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        goad_each_creature_of(g, item, |controller| controller == player);
    }
    Ok(())
}

/// "Goad all creatures you don't control", "goad all creatures your opponents control" (CR 701.15a). Disrupt Decorum and Fast
/// Forward print it.
pub fn goad_each_opposing_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    goad_each_creature_of(g, item, |controller| controller != item.controller);
    Ok(())
}

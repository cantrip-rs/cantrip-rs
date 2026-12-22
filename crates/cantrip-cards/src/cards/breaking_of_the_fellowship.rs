use cantrip_api::*;
use cantrip_mechanics::{fight, targets, the_ring};
use cantrip_oracle as oracle;

/// "Another target creature that player controls" (CR 115.1, 115.3, 601.2c): a creature under the control of the player who controls
/// the creature in the first slot, and not that creature.
fn another_creature_that_player_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && matches!((t, q.chosen_targets().first()), (Target::Object(id), Some(&Target::Object(first)))
            if id != first && q.controller(id) == q.controller(first))
}

/// "Target creature an opponent controls deals damage equal to its power to another target creature that player controls. The Ring
/// tempts you." (CR 120.3, 609.7, 608.2b, 701.54a): the bite is judged as the spell resolves, a creature that is no longer a legal
/// target dealing nothing; the spell still resolves, so the Ring tempts, as long as one of its targets is still legal (CR 608.2b).
fn bite_then_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    fight::first_target_bites_second(g, item)?;
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_AN_OPPONENT_CONTROLS, target(another_creature_that_player_controls)], bite_then_the_ring_tempts_you),
    ..oracle::BREAKING_OF_THE_FELLOWSHIP
};

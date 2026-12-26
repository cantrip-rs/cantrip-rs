use cantrip_api::*;
use cantrip_mechanics::{effects, history::creatures_died_this_turn, targets};
use cantrip_oracle as oracle;

/// "Bontu can't attack ... unless a creature died under your control this turn" (CR 508.1c, 700.4): asked of this creature as attackers
/// are declared.
fn attacks_only_after_a_death(q: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    asker.source != attacker || creatures_died_this_turn(q, Some(asker.controller)) > 0
}

/// "... can't ... block unless a creature died under your control this turn" (CR 509.1b).
fn blocks_only_after_a_death(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    source != blocker || creatures_died_this_turn(q, Some(q.controller(source))) > 0
}

/// "Scry 1. Each opponent loses 1 life and you gain 1 life." (CR 701.22a, 119.3).
fn scry_and_drain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry_one(g, item)?;
    effects::each_opponent_loses_1_life_you_gain_1(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}").and(sacrifice(1, targets::filters::another_creature)),
        scry_and_drain,
        "{1}{B}, Sacrifice another creature: Scry 1. Each opponent loses 1 life and you gain 1 life.",
    )],
    attack_rules: &[attacks_only_after_a_death],
    block_rules: &[blocks_only_after_a_death],
    ..oracle::BONTU_THE_GLORIFIED
};

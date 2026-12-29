use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "For each player" is the controller (a slot of their own) and each opponent (a slot each, in seat order) (CR 601.2c, 115.1).
const YOUR_OWN: TargetSpec = targets::CREATURE_YOU_CONTROL.between(0, 1).labelled("Creature you control");
const FOR_EACH_OPPONENT: TargetSpec = targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT.labelled("Creature {player} controls");

/// "Each creature with one or more counters on it can't attack you or planeswalkers you control unless its controller pays {X},
/// where X is the number of counters on that creature." (CR 508.1d, 508.1h, 122.1): counters of every kind (the ruling), counted as
/// the attackers are declared.
fn attack_cost(q: &dyn Query, asker: &Asker, attacker: ObjectId, target: Target) -> Option<ManaCost> {
    if !statics::attacks_you_or_your_planeswalker(q, asker, target) {
        return None;
    }
    let x = effects::counters_on(q, attacker);
    (x > 0).then(|| ManaCost::defined_x(x))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::plus_one_counter_on_each_target,
        "At the beginning of your end step, for each player, put a +1/+1 counter on up to one target creature that player controls.",
    )
    .targets(&[YOUR_OWN, FOR_EACH_OPPONENT])],
    attack_costs: &[attack_cost],
    ..oracle::NILS_DISCIPLINE_ENFORCER
};

use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each permanent sacrificed this turn" (CR 601.2f, 118.7a): every player's, tokens
/// too. Its mana value stays 7.
fn less_per_permanent_sacrificed_this_turn(q: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let sacrificed: usize = q.state().seats().map(|player| history::permanents_sacrificed_this_turn(q, player)).sum();
    CostDelta::less(sacrificed as u32)
}

/// "The Balrog can't be blocked except by legendary creatures" (CR 509.1b, 205.4a).
fn cant_be_blocked_except_by_legendary_creatures(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    source != attacker || q.chars(blocker).supertypes.legendary
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_per_permanent_sacrificed_this_turn],
    block_rules: &[cant_be_blocked_except_by_legendary_creatures],
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::destroy_first_target,
        "When The Balrog dies, destroy target artifact or creature an opponent controls.",
    )
    .targets(&[targets::ARTIFACT_OR_CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::THE_BALROG_DURINS_BANE
};

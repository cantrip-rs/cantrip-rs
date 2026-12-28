use cantrip_api::*;
use cantrip_mechanics::{counters, effects, targets, triggers::AN_OPPONENT_ATTACKS_YOU};
use cantrip_oracle as oracle;

/// "Target creature attacking you" (CR 506.3, 508.1b): attacking the player, so a creature attacking a planeswalker or battle
/// its controller has is not one (the ruling).
fn creature_attacking_you(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.state().attackers.iter().any(|a| a.id == id && a.target == Target::Player(asker.controller)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            AN_OPPONENT_ATTACKS_YOU,
            counters::one_on_each_target::<{ CounterKind::Stun as usize }>,
            "Whenever an opponent attacks you, choose target creature attacking you. Put a stun counter on that creature.",
        )
        .targets(&[target(creature_attacking_you)]),
        ability(cost("{3}{U}"), effects::proliferate, "{3}{U}: Proliferate."),
    ],
    ..oracle::LULU_STERN_GUARDIAN
};

use cantrip_api::*;
use cantrip_mechanics::{effects, ninjutsu::ninjutsu, targets, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "Target creature you control that doesn't have a +1/+1 counter on it" (CR 115.1, 122.1): a creature its controller controls with no
/// +1/+1 counter, checked on the battlefield when the trigger goes on the stack.
fn creature_you_control_without_a_plus_one_counter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_YOU_CONTROL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.obj(id).counters(CounterKind::PlusOne) == 0)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu(
            mana("{1}{G}"),
            "Ninjutsu {1}{G} ({1}{G}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::plus_one_counter_on_target,
            "Whenever this creature deals combat damage to a player, put a +1/+1 counter on target creature you control that doesn't have a +1/+1 counter on it.",
        )
        .targets(&[target(creature_you_control_without_a_plus_one_counter)]),
    ],
    ..oracle::COILING_STALKER
};

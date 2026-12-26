use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player sacrifices a creature, you may put a +1/+1 counter on Thraximundar." (CR 603.2, 122.1, 701.21a.) Every
/// player's sacrifice counts; the controller of Thraximundar is asked (CR 603.5) and nothing is asked once it has left.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::defending_player_sacrifices_a_creature,
            "Whenever Thraximundar attacks, defending player sacrifices a creature of their choice.",
        ),
        triggered(
            triggers::A_PLAYER_SACRIFICES_A_CREATURE,
            effects::may_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
            "Whenever a player sacrifices a creature, you may put a +1/+1 counter on Thraximundar.",
        ),
    ],
    ..oracle::THRAXIMUNDAR
};

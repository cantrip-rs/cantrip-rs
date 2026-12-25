use cantrip_api::*;
use cantrip_mechanics::delayed;
use cantrip_mechanics::effects::{this_cant_be_blocked_this_turn, this_gets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{U}"), delayed::exile_this_then_return_at_next_end_step_0, "{U}: Exile this creature. Return it to the battlefield under its owner's control at the beginning of the next end step."),
        ability(cost("{U}"), this_cant_be_blocked_this_turn, "{U}: This creature can't be blocked this turn."),
        ability(cost("{1}"), this_gets::<1, -1>, "{1}: This creature gets +1/-1 until end of turn."),
        ability(cost("{1}"), this_gets::<-1, 1>, "{1}: This creature gets -1/+1 until end of turn."),
    ],
    delayed: &[delayed_trigger(delayed::return_exiled_to_battlefield, "Return it to the battlefield under its owner's control.")],
    ..oracle::AETHERLING
};

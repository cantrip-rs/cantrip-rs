use cantrip_api::*;
use cantrip_mechanics::{clockwork, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        clockwork::attacks_or_blocks("Whenever this creature attacks or blocks, remove a +1/+1 counter from it at end of combat."),
        ability(cost("{3}"), effects::plus_one_counter_on_this, "{3}: Put a +1/+1 counter on this creature."),
    ],
    delayed: &[delayed_trigger(
        clockwork::remove_plus_one_at_end_of_combat,
        "Whenever this creature attacks or blocks, remove a +1/+1 counter from it at end of combat.",
    )],
    enters: Some(effects::enters_with_plus_one_counters::<6>),
    ..oracle::CLOCKWORK_DRAGON
};

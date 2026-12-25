use cantrip_api::*;
use cantrip_mechanics::{bolster, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, bolster::effect::<2>, "When this creature enters, bolster 2."),
        triggered(
            when_asked(EventMask::ATTACKS, triggers::creature_you_control_with_a_plus_one_counter_attacks),
            effects::tap_targets,
            "Whenever a creature you control with a +1/+1 counter on it attacks, tap target creature defending player controls.",
        )
        .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS]),
    ],
    ..oracle::ELITE_SCALEGUARD
};

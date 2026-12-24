use cantrip_api::*;
use cantrip_mechanics::{effects, protection, targets, tokens, triggers::{self, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// The last ability's "this creature or another creature you control ... if it had a +1/+1 counter on it" (CR 603.10a, 603.4) is
/// `creature_you_control_with_a_plus_one_counter_dies`: each creature is judged as it last was on the battlefield, so that part of the
/// condition can't change before the ability resolves, and one that dies together with this creature is seen.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::plus_one_counter_on_target, "When this creature enters, put a +1/+1 counter on target creature you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_you_control_with_a_plus_one_counter_dies),
            tokens::create_a_knight,
            "Whenever this creature or another creature you control dies, if it had a +1/+1 counter on it, create a 2/2 white Knight creature token with vigilance.",
        ),
    ],
    statics: &[protection::from_multicolored("Protection from multicolored")],
    ..oracle::BASRIS_LIEUTENANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::KNIGHT];

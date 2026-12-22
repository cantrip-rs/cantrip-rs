use cantrip_api::*;
use cantrip_mechanics::{blitz, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ATTACKS, effects::target_creature_gets::<1, 0>, "Whenever this creature attacks, target creature gets +1/+0 until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    ways: &[blitz::way(mana("{1}{R}"), "Blitz {1}{R}")],
    end_step_riders: blitz::RIDERS,
    delayed: blitz::DELAYED,
    statics: &[blitz::HASTE_AND_DRAW],
    ..oracle::MAYHEM_PATROL
};

use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets::{self, filters};
use cantrip_mechanics::tokens::{self, THOPTER};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            tokens::create_a_thopter,
            "When Pia Nalaar enters, create a 1/1 colorless Thopter artifact creature token with flying.",
        ),
        ability(cost("{1}{R}"), effects::target_creature_gets::<1, 0>, "{1}{R}: Target artifact creature gets +1/+0 until end of turn.")
            .targets(&[targets::ARTIFACT_CREATURE]),
        ability(
            cost("{1}").and(sacrifice(1, filters::artifact)),
            effects::first_target_cant_block_this_turn,
            "{1}, Sacrifice an artifact: Target creature can't block this turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::PIA_NALAAR
};

pub static EXTRA: &[&CardDef] = &[&THOPTER];

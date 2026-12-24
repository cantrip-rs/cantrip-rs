use cantrip_api::*;
use cantrip_mechanics::{effects, goad, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::take_the_initiative,
            "When this creature enters, you take the initiative.",
        ),
        ability(
            cost("{1}{R}").and(sacrifice(1, targets::filters::artifact_or_creature)),
            goad::goad_first_target,
            "Crown of Madness — {1}{R}, Sacrifice an artifact or creature: Goad target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::BLOODBOIL_SORCERER
};

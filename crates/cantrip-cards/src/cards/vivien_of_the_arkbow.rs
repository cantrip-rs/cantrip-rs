use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets};
use cantrip_oracle as oracle;

const TRAMPLE: u128 = Keywords::of(&[Keyword::Trample]).0;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), effects::two_plus_one_counters_on_target, "+2: Put two +1/+1 counters on up to one target creature.")
            .targets(&[targets::CREATURE.optional()]),
        ability(
            loyalty(-3),
            fight::first_target_bites_second,
            "\u{2212}3: Target creature you control deals damage equal to its power to target creature you don't control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL]),
        ability(
            loyalty(-9),
            effects::creatures_you_control_get_and_gain::<4, 4, TRAMPLE>,
            "\u{2212}9: Creatures you control get +4/+4 and gain trample until end of turn.",
        ),
    ],
    ..oracle::VIVIEN_OF_THE_ARKBOW
};

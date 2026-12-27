use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<1>, "When this creature enters, you get {E} (an energy counter)."),
        ability(
            Cost::pay_energy(1),
            effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Haste]).0 }>,
            "Pay {E}: Target creature gains haste until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::SPONTANEOUS_ARTIST
};

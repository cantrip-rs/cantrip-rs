use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                TAP,
                effects::gain_control_of_target_while_source_tapped,
                "{T}: For as long as this creature remains tapped, gain control of target creature of an opponent's choice they control.",
            )
            .targets(&[targets::CREATURE_OF_AN_OPPONENTS_CHOICE_THEY_CONTROL]),
    ],
    may_not_untap: true,
    ..oracle::PREACHER
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                TAP,
                effects::gain_control_of_target_while_you_control_source_and_it_is_tapped,
                "{T}: Gain control of target creature for as long as you control Rubinia Soulsinger and Rubinia Soulsinger remains tapped.",
            )
            .targets(&[targets::CREATURE]),
    ],
    may_not_untap: true,
    ..oracle::RUBINIA_SOULSINGER
};

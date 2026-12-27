use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                TAP,
                effects::gain_control_of_target_while_you_control_source_and_it_is_tapped,
                "{T}: Gain control of target legendary creature for as long as you control this creature and this creature remains tapped.",
            )
            .targets(&[targets::LEGENDARY_CREATURE]),
    ],
    may_not_untap: true,
    ..oracle::WILLOW_SATYR
};

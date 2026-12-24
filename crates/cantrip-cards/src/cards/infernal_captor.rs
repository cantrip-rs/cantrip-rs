use cantrip_api::*;
use cantrip_mechanics::{effects, exploit, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            effects::gain_control_untap_haste_until_end_of_turn,
            "When this creature exploits a creature, gain control of target artifact or creature until end of turn. Untap that permanent. It gains haste until end of turn.",
        )
        .targets(&[targets::ARTIFACT_OR_CREATURE]),
    ],
    ..oracle::INFERNAL_CAPTOR
};

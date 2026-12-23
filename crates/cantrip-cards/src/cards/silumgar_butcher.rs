use cantrip_api::*;
use cantrip_mechanics::{effects, exploit, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            effects::target_creature_gets::<-3, -3>,
            "When this creature exploits a creature, target creature gets -3/-3 until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::SILUMGAR_BUTCHER
};

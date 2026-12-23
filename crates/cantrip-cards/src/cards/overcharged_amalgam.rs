use cantrip_api::*;
use cantrip_mechanics::{effects, exploit, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            effects::counter_first_target_spell_or_ability,
            "When this creature exploits a creature, counter target spell, activated ability, or triggered ability.",
        )
        .targets(&[targets::SPELL_OR_ABILITY]),
    ],
    ..oracle::OVERCHARGED_AMALGAM
};

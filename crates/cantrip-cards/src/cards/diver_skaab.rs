use cantrip_api::*;
use cantrip_mechanics::{exploit, library, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        exploit::EXPLOIT,
        triggered(
            exploit::THIS_EXPLOITS_A_CREATURE,
            library::owner_puts_first_target_on_top_or_bottom,
            "When this creature exploits a creature, target creature's owner puts it on their choice of the top or bottom of their library.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::DIVER_SKAAB
};

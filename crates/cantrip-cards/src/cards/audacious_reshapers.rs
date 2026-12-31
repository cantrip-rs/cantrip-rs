use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(sacrifice(1, targets::filters::artifact)),
        library::reveal_until_artifact_onto_battlefield_rest_to_bottom_then_damage,
        "{T}, Sacrifice an artifact: Reveal cards from the top of your library until you reveal an artifact card. Put that card onto the battlefield and the rest on the bottom of your library in a random order. This creature deals damage to you equal to the number of cards revealed this way.",
    )],
    ..oracle::AUDACIOUS_RESHAPERS
};

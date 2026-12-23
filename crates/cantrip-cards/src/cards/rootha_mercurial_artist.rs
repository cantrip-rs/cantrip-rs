use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{2}, Return Rootha to its owner's hand" is a cost (CR 118.1, 602.1a), paid as the ability is put on the stack.
        ability(
            cost("{2}").and(RETURN_THIS),
            copy::copy_target_spell,
            "{2}, Return Rootha to its owner's hand: Copy target instant or sorcery spell you control. You may choose new targets for the copy.",
        )
        .targets(&[targets::INSTANT_OR_SORCERY_SPELL_YOU_CONTROL]),
    ],
    ..oracle::ROOTHA_MERCURIAL_ARTIST
};

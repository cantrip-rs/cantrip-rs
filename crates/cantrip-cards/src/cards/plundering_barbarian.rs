use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "When this creature enters, choose one" (CR 700.2): one mode, chosen as the trigger goes on the stack.
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Smash the Chest \u{2014} Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(
        tokens::create_a_treasure,
        "Pry It Open \u{2014} Create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
    ),
])
.choose(1, 1);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014} \u{2022} Smash the Chest \u{2014} Destroy target artifact. \u{2022} Pry It Open \u{2014} Create a Treasure token.",
    )],
    ..oracle::PLUNDERING_BARBARIAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];

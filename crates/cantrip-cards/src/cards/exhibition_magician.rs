use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(tokens::create_a_citizen, "Create a 1/1 green and white Citizen creature token."),
    mode(tokens::create_a_treasure, "Create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014}\n\u{2022} Create a 1/1 green and white Citizen creature token.\n\u{2022} Create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
    )],
    ..oracle::EXHIBITION_MAGICIAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::CITIZEN, &tokens::TREASURE];

use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "Another target Elf card from your graveyard" (CR 115.1, 109.5, 400.7e): a card of your graveyard that is an Elf, other than
/// the card this one became when it died. "Elf" is a word of this card's text (CR 612.2), read as the target is chosen.
fn another_elf_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::another_card_in_your_graveyard(q, asker, t, &[]) && targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Elf])
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, effects::return_first_target_to_hand, "When this creature dies, return another target Elf card from your graveyard to your hand.")
        .targets(&[target(another_elf_card_in_your_graveyard)])],
    ..oracle::ELDERFANG_RITUALIST
};

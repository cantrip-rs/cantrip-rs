use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "Reveal the top four cards of your library. Put all Elf cards revealed this way into your hand and the rest on the bottom of
/// your library in any order." (CR 701.20a, 401.4): every Elf card, of any card type; Elf is a word of the text (CR 612.2).
fn reveal_four_elves_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let elf = g.words(item.object).subtype(Subtype::Elf);
    library::reveal_top_all_to_hand_rest_to_bottom_in_any_order(g, item, 4, &|chars| chars.has_subtype(elf))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        reveal_four_elves_to_hand,
        "When this creature enters, reveal the top four cards of your library. Put all Elf cards revealed this way into your hand and the rest on the bottom of your library in any order.",
    )],
    ..oracle::SYLVAN_MESSENGER
};

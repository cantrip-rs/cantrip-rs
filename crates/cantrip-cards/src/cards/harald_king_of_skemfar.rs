use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top, Rest};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Look at the top five cards of your library. You may reveal an Elf, Warrior, or Tyvar card from among them and put it into
/// your hand. Put the rest on the bottom of your library in a random order." (CR 401.4, 701.20a, 205.3): Tyvar is a
/// planeswalker type (CR 205.3j). The types are words of this card's text (CR 612.2).
fn look(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let types = [words.subtype(Subtype::Elf), words.subtype(Subtype::Warrior), words.subtype(Subtype::Tyvar)];
    look_at_top(g, item.controller, item.object, 5, (0, 1), true, |c| types.iter().any(|&t| c.has_subtype(t)), Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        look,
        "When Harald enters, look at the top five cards of your library. You may reveal an Elf, Warrior, or Tyvar card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::HARALD_KING_OF_SKEMFAR
};

use cantrip_api::*;
use cantrip_mechanics::triggers::LANDFALL;
use cantrip_mechanics::{choose_color, library};
use cantrip_oracle as oracle;

/// "Landfall — Whenever a land you control enters, add one mana of any color. Then if this is the second time this ability
/// has resolved this turn, reveal cards from the top of your library until you reveal an Elf or Elemental card. Put that card
/// into your hand and the rest on the bottom of your library in a random order." The ability has no target and is not
/// triggered by mana, so it is no mana ability (CR 605.1b) and uses the stack. Which resolution this is is asked of this
/// turn's history, of this Nissa's ability alone (CR 113.2c): only the second reveals. "Elf" and "Elemental" are words of
/// its text (CR 612.2); a library holding neither is revealed whole and put back in a random order (CR 701.20).
fn landfall(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = choose_color(g, item.controller, item.object)?;
    g.add_mana(item.controller, color.mana(), 1);
    g.end_sentence();
    if g.history().resolutions(item) != 1 {
        return Ok(());
    }
    let words = g.words(item.object);
    let (elf, elemental) = (words.subtype(Subtype::Elf), words.subtype(Subtype::Elemental));
    library::reveal_until_to_hand_rest_to_bottom(g, item.controller, &|q, card| {
        let chars = q.chars(card);
        chars.has_subtype(elf) || chars.has_subtype(elemental)
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        landfall,
        "Landfall \u{2014} Whenever a land you control enters, add one mana of any color. Then if this is the second time this ability has resolved this turn, reveal cards from the top of your library until you reveal an Elf or Elemental card. Put that card into your hand and the rest on the bottom of your library in a random order.",
    )
    .produces_mana()],
    ..oracle::NISSA_RESURGENT_ANIMIST
};

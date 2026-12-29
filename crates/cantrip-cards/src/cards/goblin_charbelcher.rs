use cantrip_api::*;
use cantrip_mechanics::{damage_target, library, targets};
use cantrip_oracle as oracle;

/// "Reveal cards from the top of your library until you reveal a land card. This artifact deals damage equal to the number of
/// nonland cards revealed this way to any target. If the revealed land card was a Mountain, this artifact deals double that damage
/// instead. Put the revealed cards on the bottom of your library in any order." (CR 701.20a, 205.3i, 612.2, 401.4). With no land
/// card the whole library is revealed and every card counts (the ruling).
fn belch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (found, mut revealed) = library::reveal_until_n(g, you, 1, &|q, c| q.chars(c).is(CardType::Land));
    let mountain = g.words(item.object).subtype(Subtype::Mountain);
    let times = if found.first().is_some_and(|&land| g.chars(land).has_subtype(mountain)) { 2 } else { 1 };
    damage_target(g, item, 0, revealed.len() as u32 * times);
    g.end_sentence();
    revealed.extend(found);
    let bottom = library::ask_library_order(g, you, item.object, &revealed, DestinationKind::LibraryBottom)?;
    g.arrange_library(you, &[], &bottom);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}").and(TAP),
        belch,
        "{3}, {T}: Reveal cards from the top of your library until you reveal a land card. This artifact deals damage equal to the number of nonland cards revealed this way to any target. If the revealed land card was a Mountain, this artifact deals double that damage instead. Put the revealed cards on the bottom of your library in any order.",
    )
    .targets(&[targets::ANY])],
    ..oracle::GOBLIN_CHARBELCHER
};

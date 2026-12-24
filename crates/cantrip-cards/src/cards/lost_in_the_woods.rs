use cantrip_api::*;
use cantrip_mechanics::{top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Reveal the top card of your library. If it's a Forest card, remove that creature from combat. Then put the revealed card
/// on the bottom of your library." "That creature" is the attacker the trigger is about (CR 506.4); it stays tapped (the
/// ruling). The card is revealed and put on the bottom whether or not that creature is still there.
fn reveal_and_remove_the_attacker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&card) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.reveal(you, &[card]);
    // The land type as this enchantment's text has it now (CR 612).
    let forest = g.words(item.object).subtype(Subtype::Forest);
    if g.chars(card).has_subtype(forest)
        && let Some(creature) = item.subject.object()
    {
        g.remove_from_combat(creature);
    }
    g.arrange_library(you, &[], &[card]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::creature_attacks_you_or_a_planeswalker_you_control),
        reveal_and_remove_the_attacker,
        "Whenever a creature attacks you or a planeswalker you control, reveal the top card of your library. If it's a Forest card, remove that creature from combat. Then put the revealed card on the bottom of your library.",
    )],
    ..oracle::LOST_IN_THE_WOODS
};

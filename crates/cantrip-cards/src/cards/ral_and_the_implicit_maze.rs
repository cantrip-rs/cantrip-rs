use cantrip_api::*;
use cantrip_mechanics::{effects, library, tokens};
use cantrip_oracle as oracle;

/// "This Saga deals 2 damage to each creature and planeswalker your opponents control" (CR 120.3, 608.2c): one damage event.
fn chapter_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::damage_each_creature_and_planeswalker_where(g, item, 2, |g, id| g.state().opponents(you).any(|opponent| opponent == g.controller(id)));
    Ok(())
}

/// "You may discard a card. If you do, exile the top two cards of your library. You may play them until the end of your next
/// turn": the discard is chosen as the ability resolves (CR 701.9), and the exile follows a card that was actually discarded.
fn chapter_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_discard_a_card(g, item)? {
        library::exile_top_two_cards_play_until_end_of_next_turn(g, item)?;
    }
    Ok(())
}

/// "Create a Spellgorger Weird token." A token created by name has the characteristics of the Oracle card of that name (CR
/// 111.11, ruling 2024-06-07): Spellgorger Weird's own definition, its name and its mana cost among them.
fn chapter_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &super::spellgorger_weird::CARD, 1, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, chapter_one, "I \u{2014} This Saga deals 2 damage to each creature and planeswalker your opponents control."),
        chapter(2, chapter_two, "II \u{2014} You may discard a card. If you do, exile the top two cards of your library. You may play them until the end of your next turn."),
        chapter(3, chapter_three, "III \u{2014} Create a Spellgorger Weird token."),
    ],
    ..oracle::RAL_AND_THE_IMPLICIT_MAZE
};

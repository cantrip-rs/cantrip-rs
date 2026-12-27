use cantrip_api::*;
use cantrip_mechanics::{choose, tokens};
use cantrip_oracle as oracle;

/// "You and that player": the two, in turn order from the active player (CR 101.4), who make their tokens together.
fn you_and(g: &dyn Game, you: PlayerId, other: PlayerId) -> Vec<PlayerId> {
    g.state().apnap().filter(|&p| p == you || p == other).collect()
}

/// "Choose an opponent. You and that player each create an X/X green Treefolk creature token.
/// Choose an opponent. You and that player each create X 1/1 green Elf Warrior creature tokens." (CR 111.1, 608.2d): each
/// opponent is chosen as the spell resolves, not targeted, the same one or another. The Treefolk are X/X as they are made
/// (0/0 at X = 0, so they die). Each sentence's tokens are made together.
fn offering(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = item.x;
    let Some(first) = choose::an_opponent(g, you, item.object, "creates an X/X Treefolk, as you do", 0)? else { return Ok(()) };
    let treefolk = tokens::sized_values(g, item.object, &tokens::TREEFOLK_X_X_GREEN, (x as i32, x as i32));
    let copies: Vec<(Copiable, PlayerId)> = you_and(g, you, first).into_iter().map(|p| (treefolk, p)).collect();
    g.create_token_copies_together(&copies)?;
    g.end_sentence();
    let Some(second) = choose::an_opponent(g, you, item.object, "creates X Elf Warriors, as you do", 0)? else { return Ok(()) };
    let elf = g.card_id(&tokens::ELF_WARRIOR);
    let elves: Vec<(CardId, PlayerId)> =
        you_and(g, you, second).into_iter().flat_map(|p| std::iter::repeat((elf, p)).take(x as usize)).collect();
    g.create_tokens_together(&elves)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], offering), ..oracle::SYLVAN_OFFERING };

pub static EXTRA: &[&CardDef] = &[&tokens::TREEFOLK_X_X_GREEN, &tokens::ELF_WARRIOR];

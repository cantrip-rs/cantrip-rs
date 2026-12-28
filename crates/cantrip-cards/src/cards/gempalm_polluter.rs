use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_on_the_battlefield, targets, triggers};
use cantrip_oracle as oracle;

const LOSE: Question = Question::new("LoseLife", "have target player lose life equal to the number of Zombies on the battlefield?", "", "Lose life", "Don't lose life");

/// "When you cycle this card, you may have target player lose life equal to the number of Zombies on the battlefield" (CR 603.5,
/// 608.2d): asked as it resolves; the Zombies counted are those on the battlefield then, of any controller. Gempalm Polluter is
/// in the graveyard by then, so it is not counted. Declining or no legal player changes nothing.
fn may_lose_life_equal_to_zombies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&LOSE))? {
        return Ok(());
    }
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let zombie = g.words(item.object).subtype(Subtype::Zombie);
    let zombies = permanents_with_subtype_on_the_battlefield(g, zombie);
    g.lose_life(player, zombies as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{B}{B}"), "Cycling {B}{B} ({B}{B}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            may_lose_life_equal_to_zombies,
            "When you cycle this card, you may have target player lose life equal to the number of Zombies on the battlefield.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::GEMPALM_POLLUTER
};

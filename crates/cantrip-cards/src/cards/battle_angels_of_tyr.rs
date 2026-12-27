use cantrip_api::*;
use cantrip_mechanics::{lands_you_control, myriad, players, tokens, triggers};
use cantrip_oracle as oracle;

/// "Draw a card if that player has more cards in hand than each other player. Then you create a Treasure token if that player
/// controls more lands than each other player. Then you gain 3 life if that player has more life than each other player."
/// (CR 608.2c): three separate questions, each asked when the instruction reaches it, so the card drawn counts for none of the
/// others. "Each other player" is everyone else in the game, this ability's controller among them, and a tie is not more.
fn rob_the_one_with_the_most(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(they) = item.subject else { return Ok(()) };
    let you = item.controller;
    if players::with_more_than_each_other(g, |p| g.hand_of(p).len() as i64) == Some(they) {
        g.draw(you, 1);
    }
    if players::with_more_than_each_other(g, |p| lands_you_control(g, p) as i64) == Some(they) {
        tokens::create_treasure(g, you)?;
    }
    if players::with_more_than_each_other(g, |p| i64::from(g.state().player(p).life)) == Some(they) {
        g.gain_life(you, 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        myriad::TRIGGER,
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            rob_the_one_with_the_most,
            "Whenever this creature deals combat damage to a player, draw a card if that player has more cards in hand than each other player. Then you create a Treasure token if that player controls more lands than each other player. Then you gain 3 life if that player has more life than each other player.",
        ),
    ],
    delayed: &[myriad::EXILE],
    ..oracle::BATTLE_ANGELS_OF_TYR
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];

use cantrip_api::*;
use cantrip_mechanics::{effects, players, triggers};
use cantrip_oracle as oracle;

const MAY_DRAW: Question = Question::new("Draw", "draw a card?", "", "Draw a card", "Don't draw");

/// "Each of that player's opponents may draw a card" (CR 102.2, 101.4, 121.2c): the opponents of the player who cast the
/// spell, whoever controls this creature, choose in turn order from the active player, then those who said yes draw.
fn each_of_that_players_opponents_may_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(caster) = item.subject.player() else { return Ok(()) };
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(caster).any(|o| o == p)).collect();
    let mut draws = Vec::new();
    players::each_in_turn(g, &opponents, |g, player| {
        if effects::ask_may_draw(g, player, item.object, 1, &MAY_DRAW)? {
            draws.push(player);
        }
        Ok(())
    })?;
    for player in draws {
        g.draw(player, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::A_PLAYER_CASTS_A_NONCREATURE_SPELL,
        each_of_that_players_opponents_may_draw,
        "Whenever a player casts a noncreature spell, each of that player's opponents may draw a card.",
    )],
    ..oracle::HEARTWOOD_STORYTELLER
};

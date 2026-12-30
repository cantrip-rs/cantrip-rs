use cantrip_api::*;
use cantrip_mechanics::{commander, effects, players};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "DiscardHandToDrawCommander",
    "discard your hand and draw cards equal to your commander's mana value?",
    "You may discard even an empty hand",
    "Discard hand, draw",
    "Keep hand",
)
.no_default();

/// "Each player may discard their hand and draw cards equal to the greatest mana value of a commander they own on the battlefield
/// or in the command zone" (CR 101.4, 701.9a, 121.2c, 903.3, 202.3). Each player's number is their own commanders' (0 with none). Every
/// player is asked first, in APNAP order; then the accepted hands are discarded together and each draws their own number.
fn each_player_may_discard_hand_and_draw_their_commander(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let all: Vec<PlayerId> = g.state().apnap().collect();
    let mut willing: Vec<(PlayerId, u32)> = Vec::new();
    players::each_in_turn(g, &all, |g, player| {
        let count = commander::greatest_mana_value_on_battlefield_or_in_command_zone(g, player);
        if effects::ask_may_draw(g, player, item.object, count, &ASK)? {
            willing.push((player, count));
        }
        Ok(())
    })?;
    let hands: Vec<ObjectId> = willing.iter().flat_map(|&(player, _)| g.state().zone(Zone::hand(player)).to_vec()).collect();
    g.discard_together(&hands);
    for (player, count) in willing {
        g.draw(player, count);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], each_player_may_discard_hand_and_draw_their_commander), ..oracle::IMPOSING_GRANDEUR };

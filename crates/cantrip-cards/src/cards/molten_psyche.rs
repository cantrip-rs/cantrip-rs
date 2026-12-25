use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, effects, history};
use cantrip_oracle as oracle;

/// "Each player shuffles the cards from their hand into their library, then draws that many cards. Metalcraft — If you control three or
/// more artifacts, Molten Psyche deals damage to each opponent equal to the number of cards that player has drawn this turn" (CR 120.3, 207.2c):
/// the caster's artifacts and each opponent's count are read after the draws, in the order written (CR 608.2c).
fn shuffle_draw_and_damage_by_draws(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_player_shuffles_hand_into_library_then_draws(g, item)?;
    if artifacts_you_control(g, item.controller) >= 3 {
        let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
        let mut hits: Vec<(ObjectId, Target, u32)> = Vec::new();
        for opponent in opponents {
            let drawn = history::drawn_this_turn(g, opponent) as u32;
            hits.push((item.object, Target::Player(opponent), drawn));
        }
        g.damage_together(&hits);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], shuffle_draw_and_damage_by_draws), ..oracle::MOLTEN_PSYCHE };

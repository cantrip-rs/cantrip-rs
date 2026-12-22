use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

const DRAW: Question = Question::new("Draw", "draw a card?", "", "Draw", "Don't draw");

/// "Its controller may draw a card" (CR 121.3): the Sliver's controller as the ability resolves, or as it last
/// existed (CR 608.2h), is asked, and is not offered a draw they can't make (`effects::may_draw`); a player who has left the game
/// is asked nothing (CR 800.4a).
fn its_controller_may_draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(sliver) = item.subject.object() else { return Ok(()) };
    let player = g.controller(sliver);
    if g.state().in_game(player) {
        effects::may_draw(g, player, item.object, 1, &DRAW)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::a_subtype_deals_combat_damage_to_a_player::<{ lands::sub(Subtype::Sliver) }>),
        its_controller_may_draw_a_card,
        "Whenever a Sliver deals combat damage to a player, its controller may draw a card.",
    )],
    ..oracle::SYNAPSE_SLIVER
};

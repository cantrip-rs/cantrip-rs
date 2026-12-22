use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

const DRAW: Question = Question::new("Draw", "draw a card?", "", "Draw", "Don't draw");

/// "Its controller may draw a card" (CR 121.3): the player who controlled the Sliver, the trigger's subject, is asked, and
/// is not offered a draw they can't make (`effects::may_draw`).
fn its_controller_may_draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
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

use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "you draw a card and that opponent discards a card." (CR 121.1, 701.9a, 608.2c): you draw first, then the damaged opponent (the
/// trigger's subject) chooses and discards one card, as the two actions of one instruction in order.
fn you_draw_a_card_and_that_opponent_discards_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    effects::that_player_discards_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
        you_draw_a_card_and_that_opponent_discards_a_card,
        "Whenever this creature deals damage to an opponent, you draw a card and that opponent discards a card.",
    )],
    ..oracle::FUNGAL_SHAMBLER
};

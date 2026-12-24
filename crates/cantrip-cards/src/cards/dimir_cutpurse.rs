use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "that player discards a card and you draw a card" (CR 608.2c): the damaged player (the trigger's subject) discards a card
/// of their choice, if they have one, and then you draw a card whether or not anything was discarded.
fn that_player_discards_a_card_and_you_draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::that_player_discards_a_card(g, item)?;
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        that_player_discards_a_card_and_you_draw_a_card,
        "Whenever this creature deals combat damage to a player, that player discards a card and you draw a card.",
    )],
    ..oracle::DIMIR_CUTPURSE
};

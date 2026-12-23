use cantrip_api::*;
use cantrip_mechanics::{bushido, cards_in_hand, pump};
use cantrip_oracle as oracle;

/// "{1}{R}: This creature gets +X/+0 until end of turn, where X is the number of cards in your hand." The hand is counted as the
/// ability resolves (CR 608.2h).
fn plus_x_where_x_is_cards_in_your_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = cards_in_hand(g, item.controller) as i32;
    pump(g, item.object, item.object, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        bushido::trigger::<1>("Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)"),
        ability(cost("{1}{R}"), plus_x_where_x_is_cards_in_your_hand, "{1}{R}: This creature gets +X/+0 until end of turn, where X is the number of cards in your hand."),
    ],
    ..oracle::SOKENZAN_SPELLBLADE
};

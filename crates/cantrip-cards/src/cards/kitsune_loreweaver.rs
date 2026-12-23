use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, pump};
use cantrip_oracle as oracle;

/// "{1}{W}: This creature gets +0/+X until end of turn, where X is the number of cards in your hand." X is counted once, as
/// this resolves (CR 608.2h); the hand counted is its controller's, as "your" means the controller (CR 109.5).
fn this_gets_plus_0_x_for_cards_in_your_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = cards_in_hand(g, item.controller) as i32;
    pump(g, item.object, item.object, 0, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}"),
        this_gets_plus_0_x_for_cards_in_your_hand,
        "{1}{W}: This creature gets +0/+X until end of turn, where X is the number of cards in your hand.",
    )],
    ..oracle::KITSUNE_LOREWEAVER
};

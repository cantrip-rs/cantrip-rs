use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, pump};
use cantrip_oracle as oracle;

/// "{3}{B}: This creature gets +X/+X until end of turn, where X is the number of creature cards in your graveyard. Activate only
/// once each turn." X is counted once, as this resolves (CR 608.2h); the graveyard counted is its controller's (CR 109.5).
fn this_gets_plus_x_x_for_creature_cards_in_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = creature_cards_in_graveyard(g, item.controller) as i32;
    pump(g, item.object, item.object, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{B}"),
        this_gets_plus_x_x_for_creature_cards_in_your_graveyard,
        "{3}{B}: This creature gets +X/+X until end of turn, where X is the number of creature cards in your graveyard. Activate only once each turn.",
    )
    .once_each_turn()],
    ..oracle::GRAVEROBBER_SPIDER
};

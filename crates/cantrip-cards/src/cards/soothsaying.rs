use cantrip_api::*;
use cantrip_mechanics::library::look_at_top_put_back_in_any_order;
use cantrip_oracle as oracle;

/// "Shuffle your library" (CR 701.24a).
fn shuffle_your_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.shuffle(item.controller);
    Ok(())
}

/// "Look at the top X cards of your library, then put them back in any order." (CR 107.3a, 401.4): X is the one announced.
fn look_at_the_top_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top_put_back_in_any_order(g, item.controller, item.controller, item.object, item.x as usize)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}{U}{U}"), shuffle_your_library, "{3}{U}{U}: Shuffle your library."),
        ability(cost("{X}"), look_at_the_top_x, "{X}: Look at the top X cards of your library, then put them back in any order."),
    ],
    ..oracle::SOOTHSAYING
};

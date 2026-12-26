//! Hithlain Rope. "This artifact can't be sacrificed" is the core's `Keyword::CantBeSacrificed` (CR 101.2, 701.21a): it pays no
//! sacrifice cost, and an instruction or a choice to sacrifice it can't take it.

use cantrip_api::*;
use cantrip_mechanics::effects::player_to_your_right_gains_control_of_this;
use cantrip_mechanics::lands::search_basic_land_to_battlefield;
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. The player to your right
/// gains control of this artifact."
fn search_then_pass(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    search_basic_land_to_battlefield(g, item.controller, item.object, true)?;
    player_to_your_right_gains_control_of_this(g, item);
    Ok(())
}

/// "Draw a card. The player to your right gains control of this artifact."
fn draw_then_pass(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    player_to_your_right_gains_control_of_this(g, item);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBeSacrificed]),
    abilities: &[
        ability(
            cost("{1}, {T}"),
            search_then_pass,
            "{1}, {T}: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. The player to your right gains control of this artifact.",
        ),
        ability(cost("{2}, {T}"), draw_then_pass, "{2}, {T}: Draw a card. The player to your right gains control of this artifact."),
    ],
    ..oracle::HITHLAIN_ROPE
};

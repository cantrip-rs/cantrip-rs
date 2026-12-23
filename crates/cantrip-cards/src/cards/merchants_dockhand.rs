use cantrip_api::*;
use cantrip_mechanics::{library, select, untapped_artifact_you_control};
use cantrip_oracle as oracle;

/// "Look at the top X cards of your library. Put one of them into your hand and the rest on the bottom of your library in any
/// order." X is the number of artifacts tapped to pay the cost, announced as the ability was activated (CR 107.3a, 601.2b by way
/// of 602.2b). The one taken is not revealed, and the rest go to the bottom together in the order their owner chooses (CR 401.4).
fn look_at_top_x_take_one_rest_on_bottom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_select(g, item.controller, item.object, item.x as usize, select::cards(select::exactly(1)), false, library::Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{U}, {T}").and(tap_x_untapped(untapped_artifact_you_control)),
        look_at_top_x_take_one_rest_on_bottom,
        "{3}{U}, {T}, Tap X untapped artifacts you control: Look at the top X cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order.",
    )],
    ..oracle::MERCHANTS_DOCKHAND
};

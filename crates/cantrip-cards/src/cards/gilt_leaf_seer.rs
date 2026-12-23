use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Look at the top two cards of your library, then put them back in any order." (CR 701.20e, 401.4)
fn look_at_top_two_put_back_in_any_order(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_put_back_in_any_order(g, item.controller, item.controller, item.object, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}").and(TAP),
        look_at_top_two_put_back_in_any_order,
        "{G}, {T}: Look at the top two cards of your library, then put them back in any order.",
    )],
    ..oracle::GILT_LEAF_SEER
};

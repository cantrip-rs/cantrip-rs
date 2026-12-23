use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Look at the top X cards of your library, where X is the number of cards in your hand, then put them back in any order."
/// (CR 701.20e, 401.4): X is counted as the ability resolves (CR 608.2h), so with no cards in hand nothing is looked at.
fn look_at_top_hand_size_put_back_in_any_order(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.hand_of(item.controller).len();
    library::look_at_top_put_back_in_any_order(g, item.controller, item.controller, item.object, x)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U}"),
        look_at_top_hand_size_put_back_in_any_order,
        "{1}{U}: Look at the top X cards of your library, where X is the number of cards in your hand, then put them back in any order.",
    )],
    ..oracle::DESCENDANT_OF_SORAMARO
};

use cantrip_api::*;
use cantrip_mechanics::{entwine, library, targets};
use cantrip_oracle as oracle;

/// The first mode's target is a player; a target no longer legal does nothing (CR 608.2b).
fn look_at_target_opponents_top_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(owner) = targets::player(g, item, 0) else {
        return Ok(());
    };
    library::look_at_top_put_back_in_any_order(g, item.controller, owner, item.object, 5)
}

fn look_at_your_top_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_put_back_in_any_order(g, item.controller, item.controller, item.object, 5)
}

/// Each mode is chosen on its own (CR 700.2). Entwined, the opponent's library is looked at first (CR 702.42b).
static MODAL: ModalDef = entwine::modal(&[
    mode(
        look_at_target_opponents_top_five,
        "Look at the top five cards of target opponent's library, then put them back in any order.",
    )
    .targets(&[targets::OPPONENT]),
    mode(look_at_your_top_five, "Look at the top five cards of your library, then put them back in any order."),
]);

/// "Entwine {U}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{U}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {U} (choose both)"],
    ..oracle::SECOND_SIGHT
};

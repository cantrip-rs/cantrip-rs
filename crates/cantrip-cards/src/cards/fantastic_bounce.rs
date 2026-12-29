use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target nonland permanent to its owner's hand. Draw a card." (CR 400.3, 608.2c). A spell whose only target has become illegal
/// does nothing (CR 608.2b), so no card is drawn then.
fn return_it_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

/// "This spell costs {2} less to cast if it targets a tapped creature." (CR 601.2f)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], return_it_then_draw),
    own_cost_changes: &[targets::costs_less_if_it_targets_a_tapped_creature::<2>],
    ..oracle::FANTASTIC_BOUNCE
};

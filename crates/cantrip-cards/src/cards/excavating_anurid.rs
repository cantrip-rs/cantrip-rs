use cantrip_api::*;
use cantrip_mechanics::statics::{have_vigilance, itself_with_threshold, plus_pt};
use cantrip_mechanics::{effects, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

const THRESHOLD: &str = "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this creature gets +1/+1 and has vigilance.";

/// "You may sacrifice a land. If you do, draw a card" (CR 701.21a, 608.2c): the draw follows only a sacrifice that happened, and
/// the sacrifice may be declined (CR 608.2d).
fn may_sacrifice_a_land_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_sacrifice(g, item.controller, item.object, select::LAND_CARD)?.is_empty() {
        return Ok(());
    }
    effects::draw_a_card(g, item)
}

/// Threshold (CR 207.2c) is one effect in two layers: vigilance in the ability layer (CR 613.1f), then +1/+1 in the power and
/// toughness layer (CR 613.4c), which continues it (CR 613.6).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_sacrifice_a_land_to_draw,
        "When this creature enters, you may sacrifice a land. If you do, draw a card.",
    )],
    statics: &[
        static_ability(Layer::Ability, itself_with_threshold, have_vigilance, THRESHOLD),
        static_ability(Layer::PtModify, itself_with_threshold, plus_pt::<1, 1>, THRESHOLD).continues(),
    ],
    ..oracle::EXCAVATING_ANURID
};

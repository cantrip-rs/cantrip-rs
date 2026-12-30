use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Draw a card. Transform this artifact." (CR 701.27a, 121.1): the draw, then the transformation, in that order.
fn draw_a_card_then_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw_a_card(g, item)?;
    g.end_sentence();
    effects::transform_self(g, item)
}

/// "Tap target nonland permanent. Transform this artifact." (CR 701.26a, 701.27a): the tap, then the transformation.
fn tap_target_then_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_targets(g, item)?;
    g.end_sentence();
    effects::transform_self(g, item)
}

pub static BACK: CardDef = CardDef {
    abilities: &[ability(cost("{1}").and(TAP), tap_target_then_transform, "{1}, {T}: Tap target nonland permanent. Transform this artifact.")
        .targets(&[targets::NONLAND_PERMANENT])],
    ..oracle::CHILLING_CHRONICLE
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}").and(TAP), draw_a_card_then_transform, "{2}, {T}: Draw a card. Transform this artifact.")],
    back: Some(&BACK),
    ..oracle::MYSTERIOUS_TOME
};

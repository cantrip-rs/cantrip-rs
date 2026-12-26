use cantrip_api::*;
use cantrip_mechanics::statics::{creatures_of_color, plus_pt, source_has_threshold};
use cantrip_oracle as oracle;

/// "White creatures ... as long as there are seven or more cards in your graveyard" (CR 207.2c, 611.3a): every white creature,
/// whoever controls it, while this enchantment's controller has threshold.
fn white_creatures_with_threshold(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    creatures_of_color::<{ Color::White as u8 }>(q, source, affected, so_far) && source_has_threshold(q, source)
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, creatures_of_color::<{ Color::White as u8 }>, plus_pt::<1, 1>, "White creatures get +1/+1."),
        static_ability(
            Layer::PtModify,
            white_creatures_with_threshold,
            plus_pt::<1, 1>,
            "Threshold \u{2014} White creatures get an additional +1/+1 as long as there are seven or more cards in your graveyard.",
        ),
    ],
    ..oracle::DIVINE_SACRAMENT
};

use cantrip_api::*;
use cantrip_mechanics::{cost_reduction::color, hand, lands::sub, targets};
use cantrip_oracle as oracle;

/// "Target opponent reveals their hand. You draw a card for each Forest and green card in it." (CR 701.20a, 121.1).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], hand::target_reveals_hand_and_you_draw_for_each::<{ sub(Subtype::Forest) }, { color(Color::Green) }>),
    ..oracle::WITHERING_GAZE
};

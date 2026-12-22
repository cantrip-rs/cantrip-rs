use cantrip_api::*;
use cantrip_mechanics::statics::{plus_pt, your_opponents_creatures};
use cantrip_oracle as oracle;

/// "Creatures your opponents control get -1/-0." A static ability (CR 604.1) that modifies power in layer 7c (CR 613.4c). It
/// applies at any moment to whatever its text indicates (CR 611.3a): creatures under an opponent's control (CR 109.5), including
/// those that enter later, and none that its controller controls.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, your_opponents_creatures, plus_pt::<-1, 0>, "Creatures your opponents control get -1/-0.")],
    ..oracle::DAMPENING_PULSE
};

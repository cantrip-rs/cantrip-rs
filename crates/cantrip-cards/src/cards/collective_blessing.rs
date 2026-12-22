use cantrip_api::*;
use cantrip_mechanics::statics::{plus_pt, your_creatures};
use cantrip_oracle as oracle;

/// "Creatures you control get +3/+3." A static ability (CR 604.1) that modifies power and toughness in layer 7c (CR 613.4c). It
/// applies at any moment to whatever its text indicates (CR 611.3a), for as long as the Blessing is on the battlefield (CR 611.3b).
/// "You" is the Blessing's controller (CR 109.5), so creatures an opponent controls are not boosted.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, your_creatures, plus_pt::<3, 3>, "Creatures you control get +3/+3.")],
    ..oracle::COLLECTIVE_BLESSING
};

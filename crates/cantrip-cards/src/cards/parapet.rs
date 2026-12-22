use cantrip_api::*;
use cantrip_mechanics::statics::{plus_pt, your_creatures};
use cantrip_oracle as oracle;

/// "You may cast this spell as though it had flash" (CR 307.5, 702.8), and "If you cast it any time a sorcery couldn't have been
/// cast, the controller of the permanent it becomes sacrifices it at the beginning of the next cleanup step" (CR 514.3a, 603.7a),
/// both by the card's flags (`cast_as_though_flash`, `untimely_cleanup_rider`), as Necromancy and Armor of Thorns print them.
///
/// "Creatures you control get +0/+1." A static ability (CR 604.1) that modifies toughness in layer 7c (CR 613.4c). It applies at
/// any moment to whatever its text indicates (CR 611.3a), for as long as the Parapet is on the battlefield (CR 611.3b). "You" is
/// the Parapet's controller (CR 109.5), so creatures an opponent controls are not changed.
pub static CARD: CardDef = CardDef {
    cast_as_though_flash: true,
    untimely_cleanup_rider: true,
    statics: &[static_ability(Layer::PtModify, your_creatures, plus_pt::<0, 1>, "Creatures you control get +0/+1.")],
    ..oracle::PARAPET
};

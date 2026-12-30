use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Hexproof" (CR 702.11) and "Creatures your opponents control attack each combat if able." (CR 508.1d, 613.1f, layer 6): the
/// creatures under an opponent's control, as the earlier layers left them.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::your_opponents_creatures,
        statics::attacks_each_combat_if_able,
        "Creatures your opponents control attack each combat if able.",
    )],
    ..oracle::ANGLER_TURTLE
};

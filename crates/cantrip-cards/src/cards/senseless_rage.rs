use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets};
use cantrip_oracle as oracle;

/// "Enchant creature. Enchanted creature gets +2/+2." (CR 303.4, 613.4c): the Aura's layer 7c power and toughness change on the
/// creature it is attached to (CR 303.4d). Madness {1}{R} (CR 702.35a) is the engine's; the discard into exile and the cast for
/// the madness cost, with the Aura's target chosen then, are not written here.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        statics::plus_pt::<2, 2>,
        "Enchanted creature gets +2/+2.",
    )],
    enchant: Some(targets::CREATURE),
    madness: Some(mana("{1}{R}")),
    ..oracle::SENSELESS_RAGE
};

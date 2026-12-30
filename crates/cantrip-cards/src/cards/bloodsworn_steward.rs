use cantrip_api::*;
use cantrip_mechanics::statics::{have_haste, plus_pt, your_commander_creatures};
use cantrip_oracle as oracle;

/// "Commander creatures you control get +2/+2 and have haste." (CR 903.3, 613.1f, 613.6): one effect in two layers. The haste is
/// the ability part, so it goes first; the +2/+2 is over the same creatures, in the later layer.
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, your_commander_creatures, have_haste, "Commander creatures you control have haste."),
        static_ability(Layer::PtModify, your_commander_creatures, plus_pt::<2, 2>, "Commander creatures you control get +2/+2.").continues(),
    ],
    ..oracle::BLOODSWORN_STEWARD
};

use cantrip_api::*;
use cantrip_mechanics::attach::{attached_creature_phases_out, attached_object, equip};
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

/// "Astral Projection \u{2014} {1}{W}: Equipped creature phases out." "Astral Projection" is a flavor word with no rules meaning
/// (CR 207.2d).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{W}"), attached_creature_phases_out, "Astral Projection \u{2014} {1}{W}: Equipped creature phases out."),
        equip(mana("{1}"), "Equip {1}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<0, 3>, "Equipped creature gets +0/+3.")],
    ..oracle::ROBE_OF_STARS
};

use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, may_attach_to_it};
use cantrip_mechanics::statics::{have_shroud, plus_pt};
use cantrip_mechanics::{lands, triggers::creature_of_subtype_enters};
use cantrip_oracle as oracle;

/// The trigger is about a Rogue creature under any player's control, and does not target it: a Rogue with shroud can get the
/// Equipment this way, and an Equipment on an opponent's creature stays its controller's (CR 301.5d).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_of_subtype_enters::<{ lands::sub(Subtype::Rogue) }>),
            may_attach_to_it,
            "Whenever a Rogue creature enters, you may attach this Equipment to it.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_shroud, "Equipped creature gets +2/+0 and has shroud."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 0>, "Equipped creature gets +2/+0 and has shroud.").continues(),
    ],
    ..oracle::CLOAK_AND_DAGGER
};

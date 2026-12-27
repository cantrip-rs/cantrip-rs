use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, equip_quality, equipped_creature_cant_be_blocked};
use cantrip_mechanics::statics::{also_a, grant_delayed_ability};
use cantrip_mechanics::triggers::ward;
use cantrip_mechanics::{lands, targets};
use cantrip_oracle as oracle;

/// "Equipped creature has ward {2}, is an Assassin in addition to its other types, and can't be blocked." The ward is an
/// ability this Equipment grants (CR 702.21a, 613.1f), so it is the creature's own; "is an Assassin in addition to its other
/// types" is a type-changing effect (CR 613.1d); "can't be blocked" has no "has", so it is a rule of the Equipment's, not an
/// ability the creature gains (CR 509.1b, `attach::equipped_creature_cant_be_blocked`).
/// "Equip legendary creature {1}" (CR 702.6c) and "Equip {3}" (CR 702.6a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        equip_quality(mana("{1}"), &[targets::LEGENDARY_CREATURE_YOU_CONTROL], "Equip legendary creature {1}"),
        equip(mana("{3}"), "Equip {3}"),
    ],
    delayed: &[ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)")],
    statics: &[
        static_ability(Layer::Type, attached_object, also_a::<{ lands::sub(Subtype::Assassin) }>, "Equipped creature is an Assassin in addition to its other types."),
        static_ability(Layer::Ability, attached_object, grant_delayed_ability, "Equipped creature has ward {2}.").continues(),
    ],
    block_rules: &[equipped_creature_cant_be_blocked],
    ..oracle::BROTHERHOOD_REGALIA
};

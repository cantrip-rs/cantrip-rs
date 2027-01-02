use cantrip_api::*;
use cantrip_mechanics::attach::{attach_to_target, attached_object, equip};
use cantrip_mechanics::statics::have_shroud;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Equipped creature has shroud." (CR 702.18a, 613.1f). "{U}{U}: Attach this Equipment to target creature you control." is an
/// ability at any time its controller has priority (CR 602.1, 701.3a); "Equip {1}" is sorcery speed (CR 702.6a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{U}{U}"), attach_to_target, "{U}{U}: Attach this Equipment to target creature you control.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        equip(mana("{1}"), "Equip {1}"),
    ],
    statics: &[static_ability(Layer::Ability, attached_object, have_shroud, "Equipped creature has shroud.")],
    ..oracle::NEUROK_STEALTHSUIT
};

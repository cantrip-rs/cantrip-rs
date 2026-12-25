use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::replacements::{damage_to_you, dealt_to_the_attached_creature_instead};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{3}"), "Equip {3}")],
    replacements: &[replacement(ReplacementKind::Damage, damage_to_you, dealt_to_the_attached_creature_instead,
        "All damage that would be dealt to you is dealt to equipped creature instead.")],
    ..oracle::PARIAHS_SHIELD
};

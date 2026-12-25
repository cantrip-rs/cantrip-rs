use cantrip_api::*;
use cantrip_mechanics::replacements::{damage_to_you, dealt_to_the_attached_creature_instead};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    replacements: &[replacement(ReplacementKind::Damage, damage_to_you, dealt_to_the_attached_creature_instead,
        "All damage that would be dealt to you is dealt to enchanted creature instead.")],
    ..oracle::PARIAH
};

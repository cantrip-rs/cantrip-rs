use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        replacements::damage_to_you_by_an_unblocked_creature_while_this_is_untapped,
        replacements::dealt_to_this_creature_instead,
        "As long as this creature is untapped, all damage that would be dealt to you by unblocked creatures is dealt to this creature instead.",
    )],
    ..oracle::VETERAN_BODYGUARD
};

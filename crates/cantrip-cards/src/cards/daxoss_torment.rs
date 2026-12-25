use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_creature_in_addition, CreatureForm};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        |g, item| becomes_creature_in_addition(g, item, &CreatureForm::new(5, 5, &[Subtype::Demon]).with(&[Keyword::Flying, Keyword::Haste]), Duration::EndOfTurn),
        "Constellation — Whenever this enchantment or another enchantment you control enters, this enchantment becomes a 5/5 Demon creature with flying and haste in addition to its other types until end of turn.",
    )],
    ..oracle::DAXOSS_TORMENT
};

use cantrip_api::*;
use cantrip_mechanics::{lands, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Tap an untapped Druid you control: Add {G}." (CR 605.1a, 118.3): a mana ability, since it adds mana and targets nothing. The
/// Druid is the cost, not {T} on Seton, so Seton may tap itself as the Druid it is.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Druid) }>),
        add(Mana::G),
        "Tap an untapped Druid you control: Add {G}.",
    )],
    ..oracle::SETON_KROSAN_PROTECTOR
};

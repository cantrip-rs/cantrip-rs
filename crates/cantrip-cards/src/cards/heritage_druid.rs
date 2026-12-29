use cantrip_api::*;
use cantrip_mechanics::{lands, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Tap three untapped Elves you control: Add {G}{G}{G}." (CR 605.1a, 118.3): a mana ability, since it adds mana and targets
/// nothing. The three Elves are the cost, not {T} on this creature, so summoning sickness does not stop it.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        tap_untapped(3, untapped_subtype_you_control::<{ lands::sub(Subtype::Elf) }>),
        add_n(Mana::G, 3),
        "Tap three untapped Elves you control: Add {G}{G}{G}.",
    )],
    ..oracle::HERITAGE_DRUID
};

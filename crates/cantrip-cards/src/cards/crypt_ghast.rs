use cantrip_api::*;
use cantrip_mechanics::{extort, lands, mana};
use cantrip_oracle as oracle;

/// "Whenever you tap a Swamp for mana, add an additional {B}." (CR 605.1b, 106.12a): a triggered mana ability, so it
/// doesn't use the stack (CR 605.4a). Any land with the Swamp type counts, and the word is read from the Ghast's own text (CR 612.2).
pub static CARD: CardDef = CardDef {
    abilities: &[
        extort::EXTORT,
        triggered(
            when_asked(EventMask::TAPPED, mana::you_tap_a_land_type_for_mana::<{ lands::sub(Subtype::Swamp) }>),
            mana::that_player_adds_an_additional::<{ Mana::B as u8 }>,
            "Whenever you tap a Swamp for mana, add an additional {B}.",
        )
        .mana_ability(TriggeredMana::One(Mana::B)),
    ],
    ..oracle::CRYPT_GHAST
};

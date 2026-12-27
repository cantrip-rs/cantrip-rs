use cantrip_api::*;
use cantrip_mechanics::{card_types, tokens::{self, CITIZEN}, triggers::THIS_ENTERS, untapped_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_two_citizens, "When this enchantment enters, create two 1/1 green and white Citizen creature tokens."),
        // "Tap three untapped creatures you control: Create a Treasure token." No {T} symbol is involved, so a creature with summoning
        // sickness may be one of the three (as Tradewind Rider's cost allows), and the enchantment itself is not tapped.
        ability(
            Cost::tap_untapped(3, untapped_you_control::<{ card_types(&[CardType::Creature]) }>),
            tokens::create_a_treasure,
            "Tap three untapped creatures you control: Create a Treasure token.",
        ),
    ],
    ..oracle::PROSPEROUS_PARTNERSHIP
};

pub static EXTRA: &[&CardDef] = &[&CITIZEN, &tokens::TREASURE];

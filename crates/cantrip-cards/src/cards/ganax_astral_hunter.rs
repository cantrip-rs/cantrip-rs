use cantrip_api::*;
use cantrip_mechanics::tokens::{self, TREASURE};
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

// Flying is a core keyword the generator reads from the card's JSON. "Choose a Background" (CR 702.124k) is a partner variant:
// it modifies the rules for deck construction in the Commander variant and functions before the game begins (CR 702.124a), and
// does nothing in play. Which two cards may be a deck's commanders together is the deck rules' (`Cantrip.Decks.DeckRules`, which
// reads the Oracle text), as for Gut, True Soul Zealot and Rograkh, Son of Rohgahh.
pub static CARD: CardDef = CardDef {
    // "Whenever Ganax or another Dragon you control enters" (CR 603.6a): Ganax itself, whatever it is as it enters, or another
    // permanent you control with the subtype Dragon as it entered, the type read through the words of Ganax's text (CR 612).
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Dragon) }>),
        tokens::create_a_treasure,
        "Whenever Ganax or another Dragon you control enters, create a Treasure token.",
    )],
    ..oracle::GANAX_ASTRAL_HUNTER
};

/// The Treasure token it makes.
pub static EXTRA: &[&CardDef] = &[&TREASURE];

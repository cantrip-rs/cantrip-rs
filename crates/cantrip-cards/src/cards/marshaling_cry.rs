use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_get_and_gain::<1, 1, { Keywords::of(&[Keyword::Vigilance]).0 }>),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ways: &[flashback::way(cost("{3}{W}"), "Flashback {3}{W}")],
    ..oracle::MARSHALING_CRY
};

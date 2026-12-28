use cantrip_api::*;
use cantrip_mechanics::{effects, lands, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Tap an untapped Wizard you control: Draw a card." (CR 602.2, 118.3, 121.1): the tap is a cost that is not the {T} symbol, so a
/// summoning-sick Wizard may pay it (CR 302.6 limits only a creature's own {T}), Azami herself included.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Wizard) }>),
        |g, item| effects::draw(g, item, 1),
        "Tap an untapped Wizard you control: Draw a card.",
    )],
    ..oracle::AZAMI_LADY_OF_SCROLLS
};

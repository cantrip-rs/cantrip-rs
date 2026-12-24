use cantrip_api::*;
use cantrip_mechanics::{entwine, targets, text_change};
use cantrip_oracle as oracle;

/// Each mode has its own target (CR 700.2c); entwined, both may be the same object (CR 601.2c).
static MODAL: ModalDef = entwine::modal(&[
    mode(
        text_change::replace_a_basic_land_type_of_target,
        "Change the text of target spell or permanent by replacing all instances of one basic land type with another. (This effect lasts indefinitely.)",
    )
    .targets(&[targets::SPELL_OR_PERMANENT]),
    mode(
        text_change::replace_a_color_word_of_target,
        "Change the text of target spell or permanent by replacing all instances of one color word with another. (This effect lasts indefinitely.)",
    )
    .targets(&[targets::SPELL_OR_PERMANENT]),
]);

/// "Entwine {2}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{2}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {2} (choose both)"],
    ..oracle::SPECTRAL_SHIFT
};

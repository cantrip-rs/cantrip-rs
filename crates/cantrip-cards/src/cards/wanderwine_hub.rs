use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "As this land enters, you may reveal a Merfolk card from your hand. If you don't, this land enters tapped. {T}: Add {W} or {U}."
/// (CR 614.1d, 701.20a, 605.1a). `lands::enters_tapped_unless_you_reveal` takes two land types, a card of either of which may be
/// revealed; this text names one, so the Merfolk type is given twice and the two tests are the same test.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_one_of(&[Color::White, Color::Blue]), "{T}: Add {W} or {U}.")],
    enters: Some(lands::enters_tapped_unless_you_reveal::<{ lands::sub(Subtype::Merfolk) }, { lands::sub(Subtype::Merfolk) }>),
    ..oracle::WANDERWINE_HUB
};

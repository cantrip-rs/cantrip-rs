use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "As this land enters, you may reveal a Faerie card from your hand. If you don't, this land enters tapped. {T}: Add {U} or {B}."
/// (CR 614.1d, 701.20a, 605.1a). The text names one type, so it is given twice to the two-type shared function.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_one_of(&[Color::Blue, Color::Black]), "{T}: Add {U} or {B}.")],
    enters: Some(lands::enters_tapped_unless_you_reveal::<{ lands::sub(Subtype::Faerie) }, { lands::sub(Subtype::Faerie) }>),
    ..oracle::SECLUDED_GLEN
};

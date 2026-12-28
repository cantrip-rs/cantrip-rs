use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "As this land enters, you may reveal an Elf card from your hand. If you don't, this land enters tapped. {T}: Add {B} or {G}."
/// (CR 614.1d, 701.20a, 605.1a). The text names one type, so it is given twice to the two-type shared function.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_one_of(&[Color::Black, Color::Green]), "{T}: Add {B} or {G}.")],
    enters: Some(lands::enters_tapped_unless_you_reveal::<{ lands::sub(Subtype::Elf) }, { lands::sub(Subtype::Elf) }>),
    ..oracle::GILT_LEAF_PALACE
};

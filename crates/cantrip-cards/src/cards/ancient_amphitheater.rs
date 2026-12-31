use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "As this land enters, you may reveal a Giant card from your hand. If you don't, this land enters tapped." (CR 614.12,
/// 701.20a): the Giant reveal helper, read through the land's words; a Giant card in hand is revealed or the land enters tapped.
/// "{T}: Add {R} or {W}." (CR 605.1a, 106.5): one mana of either colour, chosen as it is tapped.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_one_of(&[Color::Red, Color::White]), "{T}: Add {R} or {W}.")],
    enters: Some(lands::enters_tapped_unless_you_reveal::<{ lands::sub(Subtype::Giant) }, { lands::sub(Subtype::Giant) }>),
    ..oracle::ANCIENT_AMPHITHEATER
};

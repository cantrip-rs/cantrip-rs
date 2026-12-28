use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "This artifact enters tapped." (CR 614.1d) and "{T}: Add two mana of different colors." (CR 605.1a): one of the ten pairs of
/// colors, chosen as the mana is made.
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add_one_bundle_of(mana::TWO_DIFFERENT_COLORS, 0), "{T}: Add two mana of different colors.")],
    labels: mana::TWO_DIFFERENT_COLORS_LABELS,
    ..oracle::FIREMIND_VESSEL
};

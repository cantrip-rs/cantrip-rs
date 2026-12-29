use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add two mana of any one color. Spend this mana only to cast artifact spells or activate abilities of artifacts." (CR
/// 605.1a, 106.6, 109.2): one color named for both, the limit judged by `ManaRestriction::ARTIFACT_SPELLS_OR_ABILITIES_OF_ARTIFACTS`.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_any_color(2).only_for(ManaRestriction::ARTIFACT_SPELLS_OR_ABILITIES_OF_ARTIFACTS),
        "{T}: Add two mana of any one color. Spend this mana only to cast artifact spells or activate abilities of artifacts.",
    )],
    ..oracle::VEDALKEN_ENGINEER
};

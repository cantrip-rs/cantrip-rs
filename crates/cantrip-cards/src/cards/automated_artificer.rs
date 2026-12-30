use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {C}. Spend this mana only to activate an ability or cast an artifact spell." (CR 605.1a, 106.6).
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add(Mana::C).only_for(ManaRestriction::ARTIFACT_SPELLS_OR_ANY_ABILITY),
        "{T}: Add {C}. Spend this mana only to activate an ability or cast an artifact spell.",
    )],
    ..oracle::AUTOMATED_ARTIFICER
};

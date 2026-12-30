use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Spend this mana only to cast a colorless spell or to activate an ability." (CR 106.6): any ability, whatever the color of its
/// source and whatever zone it is activated from.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add(Mana::C).only_for(ManaRestriction::COLORLESS_SPELLS_OR_ANY_ABILITY),
        "{T}: Add {C}. Spend this mana only to cast a colorless spell or to activate an ability.",
    )],
    ..oracle::SAGE_OF_THE_UNKNOWABLE
};

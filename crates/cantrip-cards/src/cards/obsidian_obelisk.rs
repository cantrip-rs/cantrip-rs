use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "This artifact enters tapped." (CR 614.1d), "{T}: Add {C}." (CR 605.1a) and "{T}: Add one mana of any color. Spend this
/// mana only to cast a multicolored spell." (CR 106.6, CR 105.2b).
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(
            TAP,
            add_any_color(1).only_for(ManaRestriction::MulticoloredSpells),
            "{T}: Add one mana of any color. Spend this mana only to cast a multicolored spell.",
        ),
    ],
    ..oracle::OBSIDIAN_OBELISK
};

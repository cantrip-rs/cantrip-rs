use cantrip_api::*;
use cantrip_mechanics::{copy, mana, targets};
use cantrip_oracle as oracle;

/// "This land enters tapped." (CR 614.1c), "{T}: Add {C}." (CR 605.1a), "{2}{C}, {T}, Sacrifice this land: Copy target instant or sorcery
/// spell you control. You may choose new targets for the copy." (CR 707.10, 602.2, 118.3) and "{4}{C}, {T}, Sacrifice this land: Create a
/// token that's a copy of target creature you control." (CR 707.2, 111.1, 602.2). The sacrifice is a cost, paid as the ability is
/// activated, so the copy or the token is made whatever the spell or creature does then.
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{2}{C}, {T}").and(SACRIFICE_THIS),
            copy::copy_target_spell,
            "{2}{C}, {T}, Sacrifice this land: Copy target instant or sorcery spell you control. You may choose new targets for the copy.",
        )
        .targets(&[targets::INSTANT_OR_SORCERY_SPELL_YOU_CONTROL]),
        ability(
            cost("{4}{C}, {T}").and(SACRIFICE_THIS),
            copy::create_token_copy_of_target,
            "{4}{C}, {T}, Sacrifice this land: Create a token that's a copy of target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::MIRRORPOOL
};

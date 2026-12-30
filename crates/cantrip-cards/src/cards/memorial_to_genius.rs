use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// "This land enters tapped." (CR 614.1d) and "{T}: Add {U}." (CR 605.1a). "{4}{U}, {T}, Sacrifice this land: Draw two cards." (CR 701.21a, 602.1):
/// the sacrifice is part of the cost, paid as the ability is activated, and the two cards are drawn as it resolves.
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
        ability(
            cost("{4}{U}, {T}").and(SACRIFICE_THIS),
            |g, item| effects::draw(g, item, 2),
            "{4}{U}, {T}, Sacrifice this land: Draw two cards.",
        ),
    ],
    ..oracle::MEMORIAL_TO_GENIUS
};

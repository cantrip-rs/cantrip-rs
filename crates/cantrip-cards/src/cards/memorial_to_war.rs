use cantrip_api::*;
use cantrip_mechanics::{destroy_target, mana, targets};
use cantrip_oracle as oracle;

/// "This land enters tapped." (CR 614.1d) and "{T}: Add {R}." (CR 605.1a). "{4}{R}, {T}, Sacrifice this land: Destroy target land."
/// (CR 701.8a, 602.1): the target is any land, the sacrifice is part of the cost, and the land is destroyed as the ability resolves.
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::R), "{T}: Add {R}."),
        ability(
            cost("{4}{R}, {T}").and(SACRIFICE_THIS),
            |g, item| {
                destroy_target(g, item, 0);
                Ok(())
            },
            "{4}{R}, {T}, Sacrifice this land: Destroy target land.",
        )
        .targets(&[targets::LAND]),
    ],
    ..oracle::MEMORIAL_TO_WAR
};

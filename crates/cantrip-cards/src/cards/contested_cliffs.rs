use cantrip_api::*;
use cantrip_mechanics::{fight, lands, targets};
use cantrip_oracle as oracle;

/// "{T}: Add {C}." is a mana ability, and "{R}{G}, {T}: Target Beast creature you control fights target creature an opponent
/// controls." is an activated ability with two targets: the first a Beast creature you control, the second a creature an opponent
/// controls (CR 701.14a-b). The fight is `fight::first_target_fights_second`; if either target is no longer legal, nothing fights.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{R}{G}, {T}"), fight::first_target_fights_second, "{R}{G}, {T}: Target Beast creature you control fights target creature an opponent controls.")
            .targets(&[
                target(targets::creature_of_subtype_you_control::<{ lands::sub(Subtype::Beast) }>),
                targets::CREATURE_AN_OPPONENT_CONTROLS,
            ]),
    ],
    ..oracle::CONTESTED_CLIFFS
};

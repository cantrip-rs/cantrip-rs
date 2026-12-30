use cantrip_api::*;
use cantrip_mechanics::{players, triggers::THIS_BECOMES_TAPPED};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        triggered(
            THIS_BECOMES_TAPPED,
            players::corrupted_opponents_lose_life::<1>,
            "Corrupted \u{2014} Whenever this artifact becomes tapped, each opponent who has three or more poison counters loses 1 life.",
        ),
    ],
    ..oracle::PHYREXIAN_ATLAS
};

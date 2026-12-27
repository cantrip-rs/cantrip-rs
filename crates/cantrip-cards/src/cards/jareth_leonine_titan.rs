use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever Jareth blocks, it gets +7/+7 until end of turn." (CR 603.1, CR 611.2a) and "{W}: Jareth gains protection from the
/// color of your choice until end of turn." (CR 702.16a): the color is chosen as the ability resolves (CR 608.2d).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_BLOCKS,
            effects::this_gets::<7, 7>,
            "Whenever Jareth blocks, it gets +7/+7 until end of turn.",
        ),
        ability(
            cost("{W}"),
            effects::this_creature_gains_protection_from_chosen_color,
            "{W}: Jareth gains protection from the color of your choice until end of turn.",
        ),
    ],
    ..oracle::JARETH_LEONINE_TITAN
};

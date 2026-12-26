use cantrip_api::*;
use cantrip_mechanics::{effects, monstrosity, targets, triggers};
use cantrip_oracle as oracle;

const MONSTROSITY: &str = "{3}{G}{G}{G}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)";
const TRIGGER: &str = "When this creature becomes monstrous, destroy target creature with flying an opponent controls.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}{G}{G}{G}"), monstrosity::monstrosity_of_this::<3>, MONSTROSITY),
        triggered(triggers::THIS_BECOMES_MONSTROUS, effects::destroy_first_target, TRIGGER)
            .targets(&[targets::CREATURE_WITH_FLYING_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::ARBOR_COLOSSUS
};

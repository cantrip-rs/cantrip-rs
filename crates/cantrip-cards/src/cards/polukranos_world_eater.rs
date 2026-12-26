use cantrip_api::*;
use cantrip_mechanics::{fight, monstrosity, targets, triggers};
use cantrip_oracle as oracle;

const MONSTROSITY: &str = "{X}{X}{G}: Monstrosity X. (If this creature isn't monstrous, put X +1/+1 counters on it and it becomes monstrous.)";
const TRIGGER: &str = "When Polukranos becomes monstrous, it deals X damage divided as you choose among any number of target creatures your opponents control. Each of those creatures deals damage equal to its power to Polukranos.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{X}{X}{G}"), monstrosity::monstrosity_x_of_this, MONSTROSITY),
        // "X damage divided": the X of the monstrosity that made it monstrous (CR 701.37c, 601.2d).
        triggered(triggers::THIS_BECOMES_MONSTROUS, fight::divided_damage_then_each_strikes_back, TRIGGER)
            .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS.between(0, TargetSpec::ANY_NUMBER)])
            .divide(Divide { total: TargetSpec::COUNTED, reads: None })
            .counted_by_amount(),
    ],
    ..oracle::POLUKRANOS_WORLD_EATER
};

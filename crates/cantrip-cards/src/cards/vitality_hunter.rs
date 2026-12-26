use cantrip_api::*;
use cantrip_mechanics::{counters, monstrosity, targets, triggers};
use cantrip_oracle as oracle;

const MONSTROSITY: &str = "{X}{W}{W}: Monstrosity X. (If this creature isn't monstrous, put X +1/+1 counters on it and it becomes monstrous.)";
const TRIGGER: &str = "When this creature becomes monstrous, put a lifelink counter on each of up to X target creatures.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{X}{W}{W}"), monstrosity::monstrosity_x_of_this, MONSTROSITY),
        triggered(triggers::THIS_BECOMES_MONSTROUS, counters::one_on_each_target::<{ CounterKind::Lifelink as usize }>, TRIGGER)
            .targets(&[targets::CREATURE.between(0, TargetSpec::COUNTED)])
            .counted_by_amount(),
    ],
    ..oracle::VITALITY_HUNTER
};

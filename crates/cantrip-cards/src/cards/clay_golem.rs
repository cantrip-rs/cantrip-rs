use cantrip_api::pay::{Does, PayRule};
use cantrip_api::*;
use cantrip_mechanics::{effects, monstrosity, targets, triggers};
use cantrip_oracle as oracle;

/// "Roll a d8" as a cost (CR 706.2, 601.2h by way of 602.2b): rolled as the cost is paid, after the mana, the result being the
/// ability's X (`PayRule::rolls`). It is rolled again for each activation, one of a Golem already monstrous too.
static ROLL: PayRule = PayRule {
    does: Does { last: true, ..Does::NOTHING },
    rolls: true,
    words: |_, p| format!("Roll a d{}", p.n),
    ..PayRule::NOTHING
};

const MONSTROSITY: &str = "{6}, Roll a d8: Monstrosity X, where X is the result. (If this creature isn't monstrous, put X +1/+1 counters on it and it becomes monstrous.)";
const BERSERK: &str = "Berserk — When this creature becomes monstrous, destroy target permanent.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{6}").and(part(&ROLL, 8)), monstrosity::monstrosity_x_of_this, MONSTROSITY),
        triggered(triggers::THIS_BECOMES_MONSTROUS, effects::destroy_first_target, BERSERK).targets(&[targets::PERMANENT]),
    ],
    ..oracle::CLAY_GOLEM
};

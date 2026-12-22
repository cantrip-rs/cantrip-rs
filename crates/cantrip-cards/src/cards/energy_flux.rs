use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice this artifact unless you pay {2}." (CR 608.2, 701.21a, 118.1).
fn granted_0(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, cost("{2}"))
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            statics::all_artifacts,
            statics::grant_delayed_ability,
            "All artifacts have \"At the beginning of your upkeep, sacrifice this artifact unless you pay {2}.\"",
        ),
    ],
    delayed: &[
        triggered(
            triggers::YOUR_UPKEEP,
            granted_0,
            "At the beginning of your upkeep, sacrifice this artifact unless you pay {2}.",
        ),
    ],
    ..oracle::ENERGY_FLUX
};

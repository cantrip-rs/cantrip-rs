use cantrip_api::*;
use cantrip_mechanics::statics::{all_creatures, grant_delayed_ability};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "All creatures have "At the beginning of your upkeep, sacrifice this creature unless you pay {1}."" A static ability (CR 604.1)
/// that gives each creature on the battlefield, whoever controls it, the card's delayed ability in layer 6 (CR 613.1f, 611.3a),
/// for as long as the Mists are on the battlefield (CR 611.3b). A creature that enters later has it too.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        triggers::YOUR_UPKEEP,
        |g, item| effects::sacrifice_this_unless_pay(g, item, cost("{1}")),
        "At the beginning of your upkeep, sacrifice this creature unless you pay {1}.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        all_creatures,
        grant_delayed_ability,
        "All creatures have \"At the beginning of your upkeep, sacrifice this creature unless you pay {1}.\"",
    )],
    ..oracle::PENDRELL_MISTS
};

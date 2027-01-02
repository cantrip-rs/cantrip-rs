use cantrip_api::*;
use cantrip_mechanics::{attach, targets, triggers};
use cantrip_oracle as oracle;

/// "If enchanted creature is untapped" (CR 603.4): asked as the upkeep begins and again as the ability resolves. An Aura that has
/// left by then still names the creature it was last attached to (CR 608.2h), which is what `Obj::attached_to` keeps.
fn enchanted_creature_is_untapped(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).attached_to.is_some_and(|creature| !q.obj(creature).tapped)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::EACH_UPKEEP,
        attach::tap_enchanted,
        "At the beginning of each upkeep, if enchanted creature is untapped, tap it.",
    )
    .condition(enchanted_creature_is_untapped)],
    ..oracle::NARCOLEPSY
};

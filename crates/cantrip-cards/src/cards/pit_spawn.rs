use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice Pit Spawn unless you pay {B}{B}." (CR 608.2, 701.21a, 118.1).
fn sacrifice_pit_spawn_unless_pay(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, cost("{B}{B}"))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            sacrifice_pit_spawn_unless_pay,
            "At the beginning of your upkeep, sacrifice Pit Spawn unless you pay {B}{B}.",
        ),
        // "Whenever Pit Spawn deals damage to a creature, exile that creature." (CR 603.2, 400.7): the shared damage-to-a-creature
        // trigger, whose subject is the creature damaged; `delayed::exile_subject` exiles the subject if it is still on the battlefield,
        // so a creature that dies to the damage is not exiled.
        triggered(when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_a_creature), delayed::exile_subject, "Whenever Pit Spawn deals damage to a creature, exile that creature."),
    ],
    ..oracle::PIT_SPAWN
};

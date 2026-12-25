use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, graft::graft, targets, triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE};
use cantrip_oracle as oracle;

/// The granted ability's "destroy that creature at end of combat" (CR 603.7c): delayed ability 1 about the creature that was dealt
/// the damage. Delayed ability 0 is the granted ability itself.
fn destroy_it_at_end_of_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::at_end_of_combat(g, item, 1, item.subject);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<3>),
    abilities: &[
        graft("Graft 3 (This creature enters with three +1/+1 counters on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)"),
        ability(cost("{1}{G}"), delayed::first_target_gains_its_delayed_ability_until_end_of_turn, "{1}{G}: Until end of turn, target creature with a +1/+1 counter on it gains \"Whenever this creature deals combat damage to a creature, destroy that creature at end of combat.\"")
            .targets(&[targets::CREATURE_WITH_A_PLUS_ONE_COUNTER]),
    ],
    delayed: &[
        triggered(
            DEALS_COMBAT_DAMAGE_TO_A_CREATURE,
            destroy_it_at_end_of_combat,
            "Whenever this creature deals combat damage to a creature, destroy that creature at end of combat.",
        ),
        delayed::DESTROY_THAT_CREATURE_AT_END_OF_COMBAT,
    ],
    ..oracle::SIMIC_BASILISK
};

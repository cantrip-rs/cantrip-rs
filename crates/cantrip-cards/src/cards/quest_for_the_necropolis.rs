use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Put a quest counter on this enchantment." (CR 122.1)
fn put_a_quest_counter_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Quest, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::LANDFALL,
            put_a_quest_counter_on_this,
            "Landfall \u{2014} Whenever a land you control enters, put a quest counter on this enchantment.",
        ),
        ability(
            cost("{5}{B}").and(SACRIFICE_THIS),
            effects::return_first_target_to_battlefield,
            "{5}{B}, Sacrifice this enchantment: Put target creature card from a graveyard onto the battlefield under your control. This ability costs {1} less to activate for each quest counter on this enchantment. Activate only as a sorcery.",
        )
        .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])
        .sorcery_speed()
        .cost_change(cost_reduction::ability_cheaper_per_counter_on_this::<{ CounterKind::Quest as usize }>),
    ],
    ..oracle::QUEST_FOR_THE_NECROPOLIS
};

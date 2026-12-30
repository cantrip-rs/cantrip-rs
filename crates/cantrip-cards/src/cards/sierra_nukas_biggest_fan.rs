use cantrip_api::*;
use cantrip_mechanics::{lands, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Put a quest counter on Sierra and create a Food token." A Sierra that has left takes no counter; the Food is made all
/// the same.
fn quest_counter_and_food(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Quest, 1);
    tokens::create_a_food_token(g, item)
}

/// "Target creature you control gets +X/+X until end of turn, where X is the number of quest counters on Sierra": counted as
/// this resolves, or as Sierra last existed (CR 608.2h).
fn target_gets_x_x_for_quest_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.obj(item.object).counters(CounterKind::Quest).max(0);
    cantrip_mechanics::pump(g, item.object, creature, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever one or more creatures you control deal combat damage to a player" (CR 603.2c): one trigger for each player
        // damaged at once, however many of the creatures dealt it.
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
            quest_counter_and_food,
            "The Nuka-Cola Challenge \u{2014} Whenever one or more creatures you control deal combat damage to a player, put a quest counter on Sierra and create a Food token.",
        )
        .sums_per_subject(),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::you_sacrifice_a_subtype::<{ lands::sub(Subtype::Food) }>),
            target_gets_x_x_for_quest_counters,
            "Whenever you sacrifice a Food, target creature you control gets +X/+X until end of turn, where X is the number of quest counters on Sierra.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::SIERRA_NUKAS_BIGGEST_FAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

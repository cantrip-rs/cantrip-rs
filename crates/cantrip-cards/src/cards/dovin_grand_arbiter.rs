use cantrip_api::*;
use cantrip_mechanics::library::{self, Rest};
use cantrip_mechanics::{delayed, effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "+1: Until end of turn, whenever a creature you control deals combat damage to a player, put a loyalty counter on Dovin." A delayed
/// triggered ability (CR 603.7), so a creature that comes later this turn counts, and each creature that deals damage triggers it.
fn watch_combat_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

fn thopter_and_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_a_thopter(g, item)?;
    g.gain_life(item.controller, 1);
    Ok(())
}

fn three_of_ten(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top(g, item.controller, item.object, 10, (3, 3), false, |_| true, Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), watch_combat_damage, "+1: Until end of turn, whenever a creature you control deals combat damage to a player, put a loyalty counter on Dovin."),
        ability(loyalty(-1), thopter_and_life, "\u{2212}1: Create a 1/1 colorless Thopter artifact creature token with flying. You gain 1 life."),
        ability(loyalty(-7), three_of_ten, "\u{2212}7: Look at the top ten cards of your library. Put three of them into your hand and the rest on the bottom of your library in a random order."),
    ],
    delayed: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
        effects::put_loyalty_counter_on_this,
        "Until end of turn, whenever a creature you control deals combat damage to a player, put a loyalty counter on Dovin.",
    )],
    ..oracle::DOVIN_GRAND_ARBITER
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];

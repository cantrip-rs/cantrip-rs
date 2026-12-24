use cantrip_api::*;
use cantrip_mechanics::{choose, effects, triggers, your_upkeep};
use cantrip_oracle as oracle;

const PAY_OR_TAKE_DAMAGE: Question = Question::new(
    "Pay",
    "pay {cost}, or take 3 damage?",
    "If you don't, this enchantment deals 3 damage to you.",
    "Pay {cost}",
    "Take damage",
)
.no_default();

/// "At the beginning of the chosen player's upkeep, this enchantment deals 3 damage to that player unless they pay {1} for each
/// vortex counter on this enchantment" (CR 118.12a, 120.3): the chosen player is asked, with the cost as the counters are now
/// (CR 118.5 - a cost of {0} is still asked). The damage is a flat 3, not 3 per counter (the rulings, 2004-10-04).
fn damage_chosen_player_unless_they_pay_per_vortex_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let count = g.state().obj(item.object).counters(CounterKind::Vortex) as u32;
    if !g.may_pay(g.item_asker(item, player), item.object, of_mana(ManaCost::defined_x(count)), &PAY_OR_TAKE_DAMAGE)? {
        g.damage(item.object, Target::Player(player), 3);
    }
    Ok(())
}

/// "{X}: Put X vortex counters on this enchantment. Activate only during your upkeep." (CR 107.3, 122.1).
fn put_x_vortex_counters_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Vortex, item.x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(choose::opponent_as_enters_to_take_upkeep_damage),
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::remove_all_counters_of_kind_from_this::<{ CounterKind::Vortex as usize }>,
            "At the beginning of your upkeep, remove all vortex counters from this enchantment.",
        ),
        triggered(
            triggers::CHOSEN_PLAYERS_UPKEEP,
            damage_chosen_player_unless_they_pay_per_vortex_counter,
            "At the beginning of the chosen player's upkeep, this enchantment deals 3 damage to that player unless they pay {1} for each vortex counter on this enchantment.",
        ),
        ability(
            cost("{X}"),
            put_x_vortex_counters_on_this,
            "{X}: Put X vortex counters on this enchantment. Activate only during your upkeep.",
        )
        .condition(your_upkeep),
    ],
    ..oracle::ENERGY_VORTEX
};

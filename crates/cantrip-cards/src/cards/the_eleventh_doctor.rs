use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, suspend, targets, triggers};
use cantrip_oracle as oracle;

/// "You may exile a card from your hand with a number of time counters on it equal to its mana value. If it doesn't have suspend, it
/// gains suspend." (CR 702.62, 122.1, 608.2c): any card, a land with none; it is suspended while it has a time counter.
fn may_suspend_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let Some(&card) = choose::select(g, you, item.object, Purpose::Exile, hand, select::cards(select::up_to(1)))?.first() else { return Ok(()) };
    let time = g.mana_value(card) as i32;
    if let Some(exiled) = suspend::exile_with_that_many_time_counters(g, card, time) {
        g.end_sentence();
        suspend::gains_suspend_if_it_lacks_it(g, item.object, exiled);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            may_suspend_a_card,
            "I. AM. TALKING! \u{2014} Whenever The Eleventh Doctor deals combat damage to a player, you may exile a card from your hand with a number of time counters on it equal to its mana value. If it doesn't have suspend, it gains suspend.",
        ),
        ability(
            cost("{2}"),
            effects::target_creature_cant_be_blocked_this_turn,
            "{2}: Target creature with power 3 or less can't be blocked this turn.",
        )
        .targets(&[target(targets::creature_with_power_at_most::<3>)]),
    ],
    ..oracle::THE_ELEVENTH_DOCTOR
};

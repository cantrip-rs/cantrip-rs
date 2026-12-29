use cantrip_api::*;
use cantrip_mechanics::triggers::{subtype_you_control_deal_combat_damage_to_player, THIS_DIES};
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Each opponent loses X life and you gain X life, where X is its power." (CR 603.10a, 608.2h, 107.1b): the power it had as it
/// last was on the battlefield; X is nothing where that is below zero.
fn drain_for_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = targets::power_or_last_known(g, item.object).max(0);
    g.each_opponent_loses_life(item.controller, x);
    g.gain_life(item.controller, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Faerie) }>),
            effects::plus_one_counter_on_this,
            "Whenever one or more Faeries you control deal combat damage to a player, put a +1/+1 counter on this creature.",
        )
        .sums_per_subject(),
        triggered(THIS_DIES, drain_for_its_power, "When this creature dies, each opponent loses X life and you gain X life, where X is its power."),
    ],
    ..oracle::FAERIE_BLADECRAFTER
};

use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_mechanics::lands;
use cantrip_mechanics::targets;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::{self, creature_you_control_deals_combat_damage_to_player, THIS_LEAVES};
use cantrip_oracle as oracle;

/// "Menace" is a keyword in the characteristics. "When this creature leaves the battlefield, target opponent loses life equal
/// to its power" (CR 119.3, 603.10a): the power it last had on the battlefield (CR 113.7a), found as the ability resolves; a
/// power of 0 or less loses no life (CR 107.1b); with its target gone nothing happens (CR 608.2b).
fn opponent_loses_life_equal_to_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let power = targets::power_or_last_known(g, item.object).max(0);
    g.lose_life(opponent, power);
    Ok(())
}

/// "Whenever one or more creatures you control deal combat damage to a player, create a Food token." (CR 510.2, 603.2c): one
/// trigger for each player damaged. "Whenever you sacrifice a Food, put a +1/+1 counter on this creature." (CR 701.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, creature_you_control_deals_combat_damage_to_player),
            tokens::create_a_food_token,
            "Whenever one or more creatures you control deal combat damage to a player, create a Food token.",
        )
        .sums_per_subject(),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::you_sacrifice_a_subtype::<{ lands::sub(Subtype::Food) }>),
            plus_one_counter_on_this,
            "Whenever you sacrifice a Food, put a +1/+1 counter on Rapacious Guest.",
        ),
        triggered(
            THIS_LEAVES,
            opponent_loses_life_equal_to_power,
            "When this creature leaves the battlefield, target opponent loses life equal to its power.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::RAPACIOUS_GUEST
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

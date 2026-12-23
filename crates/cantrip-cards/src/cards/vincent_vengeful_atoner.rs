use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "It deals that much damage to each other opponent if Vincent's power is 7 or greater": the "if" stands after the effect, so it
/// is no intervening-if clause (CR 603.4). The ability triggers whatever his power is, and his power is read once, as it resolves,
/// or as he last existed on the battlefield (CR 608.2h).
fn chaos(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if targets::power_or_last_known(g, item.object) >= 7 {
        effects::this_deals_that_much_damage_to_each_other_opponent(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
            effects::plus_one_counter_on_this,
            "Whenever one or more creatures you control deal combat damage to a player, put a +1/+1 counter on Vincent.",
        )
        .sums_per_subject(),
        triggered(
            when(EventMask::DAMAGE, triggers::deals_combat_damage_to_an_opponent),
            chaos,
            "Chaos — Whenever Vincent deals combat damage to an opponent, it deals that much damage to each other opponent if Vincent's power is 7 or greater.",
        )
        .damage_amount(),
    ],
    ..oracle::VINCENT_VENGEFUL_ATONER
};

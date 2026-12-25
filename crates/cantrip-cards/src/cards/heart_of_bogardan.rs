use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, effects, targets};
use cantrip_oracle as oracle;

/// "This enchantment deals X damage to target player or planeswalker and each creature that player or that planeswalker's controller
/// controls, where X is twice the number of age counters on this enchantment minus 2" (CR 120.3): all of it at once, the counters
/// as this last existed on the battlefield once it was sacrificed (CR 608.2h), and nothing for a negative X (CR 107.1b).
fn deal_x_to_target_and_its_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let age = i32::from(g.obj(item.object).counters(CounterKind::Age));
    let x = (2 * age - 2).max(0) as u32;
    effects::damage_target_and_each_creature_its_player_controls(g, item, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{2}")),
            "Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(cumulative_upkeep::A_PLAYER_DOESNT_PAY_THIS, deal_x_to_target_and_its_creatures, "When a player doesn't pay this enchantment's cumulative upkeep, this enchantment deals X damage to target player or planeswalker and each creature that player or that planeswalker's controller controls, where X is twice the number of age counters on this enchantment minus 2.")
            .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    ],
    ..oracle::HEART_OF_BOGARDAN
};

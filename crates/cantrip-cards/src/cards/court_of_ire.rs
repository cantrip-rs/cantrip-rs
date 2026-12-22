use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, targets, triggers::{THIS_ENTERS, YOUR_UPKEEP}};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, this enchantment deals 2 damage to any target. If you're the monarch, it deals 7 damage
/// instead." (CR 120.3): the target is chosen as the trigger goes on the stack (CR 603.3d), and "if you're the monarch" is an
/// effect's condition, not an intervening "if" (CR 603.4), so it is read as the ability resolves, by its controller.
fn damage_two_or_seven_when_monarch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = if g.state().player(item.controller).monarch { 7 } else { 2 };
    damage_target(g, item, 0, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::become_monarch, "When this enchantment enters, you become the monarch."),
        triggered(YOUR_UPKEEP, damage_two_or_seven_when_monarch, "At the beginning of your upkeep, this enchantment deals 2 damage to any target. If you're the monarch, it deals 7 damage instead.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::COURT_OF_IRE
};

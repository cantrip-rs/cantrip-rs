use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets, triggers};
use cantrip_oracle as oracle;

static PAY_X_R: Question = Question::new(
    "DealXDamage",
    "pay {X}{R}?",
    "Flameblast Dragon deals X damage to the target chosen",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

/// "You may pay {X}{R}. If you do, it deals X damage to any target" (CR 107.3f, 118.12): X is chosen as the ability resolves and paid; the
/// target was chosen earlier, as the trigger went on the stack.
fn pay_x_then_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(x) = g.may_pay_x(g.item_asker(item, item.controller), item.object, cost("{X}{R}"), PayX::ANY, &PAY_X_R)? {
        damage_target(g, item, 0, x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        pay_x_then_damage,
        "Whenever this creature attacks, you may pay {X}{R}. If you do, it deals X damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::FLAMEBLAST_DRAGON
};

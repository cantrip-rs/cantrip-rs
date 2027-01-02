use cantrip_api::*;
use cantrip_mechanics::mana::your_unspent_mana_of;
use cantrip_mechanics::triggers::{INSTANT_OR_SORCERY_YOU_CAST, THIS_LEAVES};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const PAY_X: Question = Question::new(
    "DealXDamage",
    "pay {X}?",
    "When you do, Electro deals X damage to target player",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

/// "Add {R}": a triggered ability that adds mana and doesn't trigger from a mana ability is not a mana ability. It uses the
/// stack (CR 605.1b).
fn add_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::R, 1);
    Ok(())
}

/// "You may pay {X}. When you do, ..." The ability has no target. X is chosen as it resolves and paid (CR 107.3f), 0
/// included. Paying is doing it, and the reflexive ability (CR 603.12) triggers carrying X, with its target chosen as it goes
/// on the stack (the rulings).
fn pay_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_x_then_when_you_do(g, item, &CARD, &PAY_X, Target::None)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(INSTANT_OR_SORCERY_YOU_CAST, add_red, "Whenever you cast an instant or sorcery spell, add {R}.").produces_mana(),
        triggered(THIS_LEAVES, pay_x, "When Electro leaves the battlefield, you may pay {X}. When you do, he deals X damage to target player."),
    ],
    delayed: &[delayed_trigger(effects::damage_first_target_x, "When you do, he deals X damage to target player.").targets(&[targets::PLAYER])],
    mana_kept: &[your_unspent_mana_of::<{ Color::Red as usize }>],
    ..oracle::ELECTRO_ASSAULTING_BATTERY
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {G/W} to make target creature get +X/+X until end of turn?", "", "Pay {G/W}", "Don't pay");

/// "Whenever you gain life, you may pay {G/W}. When you do, ..." (CR 119.3, 603.12): the amount is this gain's own, frozen on the
/// trigger as `data[0]` (CR 608.2h), not all the life gained this turn. The payment is chosen as the ability resolves (CR 118.12,
/// 608.2d), and only a payment that happened makes the reflexive trigger, carrying the amount as its count (`reflexive_trigger_counted`).
fn may_pay_then_pump_by_life_gained(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = item.data[0] as u32;
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{G/W}"), &PAY)? {
        g.reflexive_trigger_counted(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None, amount);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // CR 111.10b: the Food is made as the attack trigger resolves, one each time it attacks.
        triggered(
            triggers::THIS_ATTACKS,
            tokens::create_a_food_token,
            "Whenever Hurska attacks, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")",
        ),
        triggered(
            triggers::YOU_GAIN_LIFE,
            may_pay_then_pump_by_life_gained,
            "Whenever you gain life, you may pay {G/W}. When you do, target creature gets +X/+X until end of turn, where X is the amount of life you gained.",
        ),
    ],
    // "When you do, target creature gets +X/+X until end of turn, where X is the amount of life you gained." The target is chosen as the
    // reflexive ability goes on the stack (CR 603.12, 115.1) and X is its count, read again as it resolves (CR 608.2h). A target that is
    // no longer legal gets nothing (CR 608.2b).
    delayed: &[delayed_trigger(
        effects::target_creature_gets_x_times::<1, 1>,
        "When you do, target creature gets +X/+X until end of turn, where X is the amount of life you gained.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::HURSKA_SWEET_TOOTH
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];

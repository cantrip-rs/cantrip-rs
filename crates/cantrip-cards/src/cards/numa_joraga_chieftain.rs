use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

const PAY_XX: Question = Question::new("PayXXForCounters", "pay {X}{X}?", "When you do, distribute X +1/+1 counters among any number of target Elves", "Pay {cost}", "Don't pay").no_default();

/// "At the beginning of combat on your turn, you may pay {X}{X}. When you do, distribute X +1/+1 counters among any number of
/// target Elves." (CR 107.3, 603.12, 601.2d): X is chosen as the cost is paid and the payment is {X}{X}, so X counters cost twice
/// X; paying it with X 0 is still doing it. Declining creates no reflexive trigger. The reflexive trigger carries that X and
/// chooses its targets, any permanents that are Elves, and how the counters are divided as it goes on the stack (the rulings).
fn you_may_pay_xx_for_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(x) = g.may_pay_x(g.item_asker(item, item.controller), item.object, cost("{X}{X}"), PayX::ANY, &PAY_XX)? else { return Ok(()) };
    let this = g.card_id(&CARD);
    g.reflexive_trigger_counted(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        you_may_pay_xx_for_counters,
        "At the beginning of combat on your turn, you may pay {X}{X}. When you do, distribute X +1/+1 counters among any number of target Elves.",
    )],
    delayed: &[delayed_trigger(effects::distribute_plus_one_counters, "When you do, distribute X +1/+1 counters among any number of target Elves.")
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Elf) }>).between(0, TargetSpec::COUNTED)])
        .divide(Divide { total: TargetSpec::COUNTED, reads: None })],
    ..oracle::NUMA_JORAGA_CHIEFTAIN
};

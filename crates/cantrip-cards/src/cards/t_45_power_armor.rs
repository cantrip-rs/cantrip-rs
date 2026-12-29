use cantrip_api::*;
use cantrip_mechanics::{attach, choose, effects, statics, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayEnergyToUntap", "pay {cost} to untap the equipped creature and put a counter on it?", "", "Pay {cost}", "Don't pay");

/// "You may pay {E}. If you do, untap equipped creature, then put your choice of a menace, trample, or lifelink counter on it." (CR
/// 118.12, 122.1b, 701.26b): the payment is offered with nothing equipped too, for nothing.
fn may_pay_to_untap_and_put_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::pay_energy(1), &PAY)?
        && let Some(creature) = attach::untap_attached(g, item)
    {
        g.end_sentence();
        if let Some(kind) = choose::counter_kind(g, item, &[CounterKind::Menace, CounterKind::Trample, CounterKind::Lifelink])? {
            g.add_counters(creature, kind, 1);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        statics::plus_pt::<3, 3>,
        "Equipped creature gets +3/+3 and doesn't untap during its controller's untap step.",
    )],
    // "Equipped creature ... doesn't untap during its controller's untap step." (CR 502.3)
    untap_bans: &[attach::attached_to_it],
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_get_energy::<2>, "When this Equipment enters, you get {E}{E} (two energy counters)."),
        triggered(
            triggers::YOUR_UPKEEP,
            may_pay_to_untap_and_put_a_counter,
            "At the beginning of your upkeep, you may pay {E}. If you do, untap equipped creature, then put your choice of a menace, trample, or lifelink counter on it.",
        ),
        attach::equip(mana("{3}"), "Equip {3}"),
    ],
    ..oracle::T_45_POWER_ARMOR
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayEnergyToDestroy", "pay {cost} to destroy {subject}?", "", "Pay {cost}", "Don't pay");

/// "You may pay an amount of {E} equal to target nonland permanent's mana value. When you do, destroy that permanent." (CR 107.14,
/// 202.3, 603.12): the target is this trigger's; the reflexive ability has none and is about that permanent. A mana value of 0 is
/// paid with no counters, and is a payment (CR 118.5).
fn may_pay_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let amount = g.mana_value(permanent);
    if g.may_pay(g.item_asker(item, item.controller), permanent, Cost::pay_energy(amount), &PAY)? {
        let this = g.card_id(&CARD);
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::Object(permanent));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_get_energy::<4>, "When this creature enters, you get {E}{E}{E}{E} (four energy counters)."),
        triggered(
            triggers::THIS_DIES,
            may_pay_its_mana_value,
            "When this creature dies, you may pay an amount of {E} equal to target nonland permanent's mana value. When you do, destroy that permanent.",
        )
        .targets(&[targets::NONLAND_PERMANENT]),
    ],
    delayed: &[delayed_trigger(effects::destroy_subject, "When you do, destroy that permanent.")],
    ..oracle::BEHEMOTH_OF_VAULT_0
};

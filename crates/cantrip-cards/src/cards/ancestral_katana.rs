use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::SAMURAI_OR_WARRIOR_YOU_CONTROL_ATTACKS_ALONE;
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "PayToAttachAncestralKatana",
    "pay {cost} to attach Ancestral Katana?",
    "When you do, attach this Equipment to it",
    "Pay {cost}",
    "Don't pay",
);

/// "You may pay {1}. When you do, ..." (CR 118.12, 603.12): the payment is asked as the trigger resolves; if it is made, the
/// reflexive ability triggers, about the creature that attacked alone.
fn may_pay_to_attach(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY)? {
        let this = g.card_id(&CARD);
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), item.subject);
    }
    Ok(())
}

/// "Attach this Equipment to it." (CR 701.3a, 400.7): nothing if the creature or this Equipment has left the battlefield.
fn attach_to_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject
        && targets::permanent(g, item.object)
        && targets::permanent(g, creature)
    {
        g.attach(item.object, creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            SAMURAI_OR_WARRIOR_YOU_CONTROL_ATTACKS_ALONE,
            may_pay_to_attach,
            "Whenever a Samurai or Warrior you control attacks alone, you may pay {1}. When you do, attach this Equipment to it.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    delayed: &[delayed_trigger(attach_to_it, "When you do, attach this Equipment to it.")],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<2, 1>, "Equipped creature gets +2/+1.")],
    ..oracle::ANCESTRAL_KATANA
};

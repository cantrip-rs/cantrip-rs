use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Cost = of_mana(mana("{2}"));

const QUESTION: Question = Question::new(
    "Pay",
    "pay {cost}?",
    "When you do, that creature deals damage equal to its power to target creature",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

/// "Whenever another creature you control enters, you may pay {2}. When you do, that creature deals damage equal to its power to
/// target creature" (CR 118.12, 603.12): the creature that entered is the trigger's subject. Asked as the trigger resolves; if the
/// payment is made, the reflexive trigger is put on the stack with that creature as its subject, and chooses its target then.
fn pay_for_it_to_deal_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(entering) = item.subject else { return Ok(()) };
    if g.may_pay(g.item_asker(item, item.controller), item.object, PAY, &QUESTION)? {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(g.card_id(&CARD), 0), Target::Object(entering));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_creature_you_control_enters),
        pay_for_it_to_deal_damage,
        "Whenever another creature you control enters, you may pay {2}. When you do, that creature deals damage equal to its power to target creature.",
    )],
    delayed: &[delayed_trigger(
        effects::that_creature_deals_damage_equal_to_its_power_to_first_target,
        "When you do, that creature deals damage equal to its power to target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::HALANA_KESSIG_RANGER
};

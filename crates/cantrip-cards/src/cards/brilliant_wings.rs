use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, triggers};
use cantrip_oracle as oracle;

static PAY_TO_ATTACH: Question =
    Question::new("AttachAura", "pay {cost} to attach {source} to the creature that entered?", "", "Pay {cost}", "Don't pay");

/// "Whenever a creature you control enters, you may pay {1}. If you do, attach this Aura to that creature." (CR 118.12,
/// 701.3a): the payment is offered even if the attach then does nothing, the creature or the Aura being gone, or the
/// creature unable to be enchanted by it (CR 701.3b).
fn pay_to_attach(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY_TO_ATTACH)? {
        g.attach(item.object, creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ENTERS,
        pay_to_attach,
        "Whenever a creature you control enters, you may pay {1}. If you do, attach this Aura to that creature.",
    )],
    statics: &[
        static_ability(Layer::Ability, attach::attached_object, statics::have_flying, "Enchanted creature has flying and hexproof."),
        static_ability(Layer::Ability, attach::attached_object, statics::have_hexproof, "Enchanted creature has flying and hexproof."),
    ],
    ..oracle::BRILLIANT_WINGS
};

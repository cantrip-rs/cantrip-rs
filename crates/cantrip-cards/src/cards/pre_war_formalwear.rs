use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, triggers};
use cantrip_oracle as oracle;

const EQUIPPED: &str = "Equipped creature gets +2/+2 and has vigilance.";

/// "Return target creature card with mana value 3 or less from your graveyard to the battlefield and attach this Equipment to
/// it" (CR 608.2b, 701.3b): the card returns even if this Equipment has left the battlefield, and it stays unattached where it
/// can't be attached to what returned (the 2024-03-08 ruling).
fn return_and_attach(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if let Some(&creature) = g.put_all_onto_battlefield(&[(card, item.controller)])?.first() {
        g.attach(item.object, creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            return_and_attach,
            "When this Equipment enters, return target creature card with mana value 3 or less from your graveyard to the battlefield and attach this Equipment to it.",
        )
        .targets(&[targets::CREATURE_CARD_WITH_MANA_VALUE_3_OR_LESS_IN_YOUR_GRAVEYARD]),
        attach::equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attach::attached_object, statics::have_vigilance, EQUIPPED),
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 2>, EQUIPPED).continues(),
    ],
    ..oracle::PRE_WAR_FORMALWEAR
};

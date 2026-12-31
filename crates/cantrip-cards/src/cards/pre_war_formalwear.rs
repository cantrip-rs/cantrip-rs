use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, triggers};
use cantrip_oracle as oracle;

const EQUIPPED: &str = "Equipped creature gets +2/+2 and has vigilance.";

/// "Return target creature card with mana value 3 or less from your graveyard to the battlefield and attach this Equipment to
/// it": the card enters under the ability's controller's control (CR 110.2a). The target is checked on resolution, so a card that
/// has left the graveyard returns nothing (CR 608.2b); the Equipment is attached to the card it returned (CR 701.3a).
fn return_and_attach(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let returned = g.put_onto_battlefield(card, item.controller, false)?;
    g.attach(item.object, returned);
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

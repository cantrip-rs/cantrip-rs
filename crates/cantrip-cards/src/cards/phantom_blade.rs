use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{have_menace, plus_pt};
use cantrip_mechanics::{destroy_target, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this Equipment enters, attach it to up to one target creature you control. Destroy up to one other target creature."
/// (CR 701.3a, 701.8a, 608.2b-c): each part is done for its own target, if one was chosen and is still legal.
fn attach_then_destroy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.attach(item.object, creature);
    }
    g.end_sentence();
    destroy_target(g, item, 1);
    Ok(())
}

const PUMP: &str = "Equipped creature gets +1/+1 and has menace.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            attach_then_destroy,
            "When this Equipment enters, attach it to up to one target creature you control. Destroy up to one other target creature.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL.optional(), targets::CREATURE_OTHER_THAN_THOSE_CHOSEN.optional()]),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_menace, PUMP),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, PUMP).continues(),
    ],
    ..oracle::PHANTOM_BLADE
};

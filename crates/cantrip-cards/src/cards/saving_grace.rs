use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::{redirection, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchanted creature" is the one this Aura is attached to as the ability resolves, or was as it left (CR 608.2h).
fn redirect_to_the_enchanted_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = g.obj(item.object).attached_to {
        redirection::this_turn(g, item, 0, creature, Target::None, Target::Object(creature));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    abilities: &[triggered(triggers::THIS_ENTERS, redirect_to_the_enchanted_creature,
        "When this Aura enters, all damage that would be dealt this turn to you and permanents you control is dealt to enchanted creature instead.")],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<0, 3>, "Enchanted creature gets +0/+3.")],
    granted_replacements: &[redirection::all_damage(redirection::to_you_or_your_other_permanents,
        "all damage that would be dealt this turn to you and permanents you control is dealt to enchanted creature instead.")],
    ..oracle::SAVING_GRACE
};

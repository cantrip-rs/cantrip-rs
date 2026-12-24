use cantrip_api::*;
use cantrip_mechanics::{attach, statics::plus_pt, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever enchanted creature attacks, its controller loses 2 life and you gain 2 life" (CR 508.1m, 119.3): the creature that
/// attacked is the trigger's subject, and "its controller" is the player who controls it as the trigger resolves. Life is lost
/// first, then gained (CR 119.3), each as its own event.
fn its_controller_loses_2_and_you_gain_2(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let its_controller = g.controller(creature);
    g.lose_life(its_controller, 2);
    g.gain_life(item.controller, 2);
    Ok(())
}

/// The Aura is an enchantment that goads the creature it is attached to: "Enchanted creature gets +2/+2 and is goaded" (CR 701.15),
/// the goader is this Aura's controller (CR 701.15b), read through `attach::attached_to_it`.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        when(EventMask::ATTACKS, triggers::attached_creature_attacks_subject),
        its_controller_loses_2_and_you_gain_2,
        "Whenever enchanted creature attacks, its controller loses 2 life and you gain 2 life.",
    )],
    statics: &[static_ability(Layer::PtModify, attach::attached_object, plus_pt::<2, 2>, "Enchanted creature gets +2/+2.")],
    goads: &[attach::attached_to_it],
    ..oracle::PARASITIC_IMPETUS
};

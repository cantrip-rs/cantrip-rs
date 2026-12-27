use cantrip_api::*;
use cantrip_mechanics::{attach, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this Aura enters, remove enchanted creature from combat. Then draw a card for each tapped creature its controller
/// controls." (CR 506.4, 608.2c, 608.2h): the creature the Aura is attached to as the ability resolves, or was as it left the
/// battlefield; its controller is asked of it as it is now, or as it last existed - as it phased out, too (CR 702.26b, 702.26d),
/// when the creature itself is not among the tapped ones. The cards are drawn by the ability's controller.
fn remove_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = g.obj(item.object).attached_to else { return Ok(()) };
    g.remove_from_combat(creature);
    g.end_sentence();
    let theirs = g.controller(creature);
    let tapped = g
        .permanents_of(theirs)
        .into_iter()
        .filter(|&id| g.obj(id).tapped && g.chars(id).is(CardType::Creature))
        .count() as u32;
    effects::draw(g, item, tapped)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_AN_OPPONENT_CONTROLS),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        remove_and_draw,
        "When this Aura enters, remove enchanted creature from combat. Then draw a card for each tapped creature its controller controls.",
    )],
    statics: &[loses_all_abilities(attach::attached_object, "Enchanted creature loses all abilities.")],
    // "Can't attack or block": rules of the Aura's (CR 113.1a), so the lost abilities do not take them away (CR 613.1f).
    attack_rules: &[attach::enchanted_creature_cant_attack],
    block_rules: &[attach::enchanted_creature_cant_block],
    ..oracle::OBSERVED_STASIS
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

const ASK: Question =
    Question::new("TakeDamage", "have Elektra deal 2 damage to you?", "When you do, she deals 4 damage to target creature", "Take 2 damage", "Don't").no_default();

/// "You may have her deal 2 damage to you. When you do, she deals 4 damage to target creature" (CR 608.2d, 603.12): choosing to is the
/// doing, whether or not the damage is prevented (CR 118.12), and only then is the second ability put on the stack and its target chosen.
fn take_2_damage_then_reflexive(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.damage(item.object, Target::Player(item.controller), 2);
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        take_2_damage_then_reflexive,
        "When Elektra enters, you may have her deal 2 damage to you. When you do, she deals 4 damage to target creature.",
    )],
    delayed: &[delayed_trigger(effects::damage_first_target::<4>, "When you do, she deals 4 damage to target creature.").targets(&[targets::CREATURE])],
    ..oracle::ELEKTRA_FEMME_FATALE
};

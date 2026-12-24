use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects::ping_subject_controller, targets, triggers};
use cantrip_oracle as oracle;

fn stomp(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    // The first sentence is a rule of the game until end of turn (CR 615.12), made even if the target is gone.
    g.damage_cant_be_prevented();
    damage_target(g, item, 0, 2);
    Ok(())
}

/// The Adventure (CR 716): Damage can't be prevented this turn. Stomp deals 2 damage to any target.
pub static STOMP: CardDef = CardDef {
    spell: spell(&[targets::ANY], stomp),
    ..oracle::STOMP
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(when(EventMask::BECAME_TARGET, triggers::this_becomes_the_target_of_a_spell_about_the_spell), ping_subject_controller::<2>, "Whenever this creature becomes the target of a spell, this creature deals 2 damage to that spell's controller.")],
    adventure: Some(&STOMP),
    ..oracle::BONECRUSHER_GIANT
};

pub static EXTRA: &[&CardDef] = &[&STOMP];

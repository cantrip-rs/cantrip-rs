use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever an opponent casts a noncreature spell, this enchantment deals 1 damage to that player." (CR 603.2, 120.3): the
/// opponent who cast it is the trigger's subject ("that player"); a creature spell, or one cast by its controller, does not trigger it.
fn one_damage_to_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_that_player(g, item, 1)
}

/// "Destroy target artifact or enchantment. This enchantment deals 2 damage to that permanent's controller." (CR 701.8, 120.3,
/// 608.2h): the controller is read before the permanent is destroyed. With the target illegal the ability does nothing (CR 608.2b).
fn destroy_it_and_two_damage_its_controller(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(permanent);
    g.destroy(permanent);
    g.damage(item.object, Target::Player(controller), 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_noncreature_spell),
            one_damage_to_that_player,
            "Whenever an opponent casts a noncreature spell, this enchantment deals 1 damage to that player.",
        ),
        ability(
            cost("{1}").and(SACRIFICE_THIS),
            destroy_it_and_two_damage_its_controller,
            "{1}, Sacrifice this enchantment: Destroy target artifact or enchantment. This enchantment deals 2 damage to that permanent's controller.",
        )
        .targets(&[targets::ARTIFACT_OR_ENCHANTMENT]),
    ],
    ..oracle::CINDERVINES
};

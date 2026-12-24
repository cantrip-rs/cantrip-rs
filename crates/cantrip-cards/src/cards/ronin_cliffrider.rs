use cantrip_api::*;
use cantrip_mechanics::{bushido, effects, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("DealDamage", "have it deal 1 damage to each creature defending player controls?", "", "Deal damage", "Don't");

/// "You may have it deal 1 damage to each creature defending player controls" (CR 120.3): those there as it resolves, at once.
fn may_shoot_the_defenders_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? { return Ok(()) }
    effects::damage_each_creature_defending_player_controls(g, item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        bushido::trigger::<1>("Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)"),
        triggered(triggers::THIS_ATTACKS, may_shoot_the_defenders_creatures,
            "Whenever this creature attacks, you may have it deal 1 damage to each creature defending player controls."),
    ],
    ..oracle::RONIN_CLIFFRIDER
};

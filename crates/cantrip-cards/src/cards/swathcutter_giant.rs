use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, it deals 1 damage to each creature defending player controls" (CR 508.1m, 120.3): every creature
/// the defending player controls on the battlefield as the trigger resolves takes 1 damage from this creature, all at once; nothing
/// happens if there is no defending player.
fn one_to_each_creature_defending_player_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_defending_player_controls(g, item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        one_to_each_creature_defending_player_controls,
        "Whenever this creature attacks, it deals 1 damage to each creature defending player controls.",
    )],
    ..oracle::SWATHCUTTER_GIANT
};

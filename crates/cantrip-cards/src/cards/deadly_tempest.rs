use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all creatures. Each player loses life equal to the number of creatures they controlled that were destroyed this
/// way." (CR 701.8a, 119.3, 608.2h): each creature that was destroyed counts for whoever controlled it as it left, none for one
/// that was indestructible or regenerated, and the players lose their life at once.
fn destroy_all_creatures_then_each_player_loses_that_much(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    let destroyed = g.destroy_all(&creatures);
    g.end_sentence();
    let losses: Vec<(PlayerId, i32)> = g
        .state()
        .apnap()
        .map(|player| (player, destroyed.permanents().iter().filter(|&&creature| g.controller(creature) == player).count() as i32))
        .filter(|&(_, lost)| lost > 0)
        .collect();
    g.lose_life_together(&losses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_all_creatures_then_each_player_loses_that_much),
    ..oracle::DEADLY_TEMPEST
};

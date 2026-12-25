use cantrip_api::*;
use cantrip_mechanics::triggers::A_PLAYER_CASTS_A_SPELL_ABOUT_THAT_PLAYER;
use cantrip_oracle as oracle;

/// "Sacrifice this enchantment. If you do, each of that player's opponents draws three cards." (CR 701.21a, 121.1): this
/// enchantment is sacrificed by its controller, and only if that really happened (it had already gone, or could not be
/// sacrificed: nothing is drawn). The opponents are those of the player who cast the spell, as the ability resolves
/// (CR 102.2): the caster's, not the enchantment's controller's, so with three players each of the two others draws when the
/// third casts.
fn sacrifice_this_then_each_of_that_players_opponents_draws_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(caster) = item.subject.player() else { return Ok(()) };
    if g.sacrifice(item.controller, &[item.object]).is_empty() {
        return Ok(());
    }
    let opponents: Vec<PlayerId> = g.state().opponents(caster).collect();
    for opponent in opponents {
        g.draw(opponent, 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        A_PLAYER_CASTS_A_SPELL_ABOUT_THAT_PLAYER,
        sacrifice_this_then_each_of_that_players_opponents_draws_three,
        "When a player casts a spell, sacrifice this enchantment. If you do, each of that player's opponents draws three cards.",
    )],
    ..oracle::STANDSTILL
};

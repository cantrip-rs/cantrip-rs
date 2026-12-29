use cantrip_api::*;
use cantrip_mechanics::triggers::A_PLAYER_CASTS_A_SPELL_ABOUT_THAT_PLAYER;
use cantrip_oracle as oracle;

/// "They lose 1 life for each spell they've cast this turn" (CR 608.2h, 119.3): counted as the ability resolves, the spell
/// that triggered it and any cast since among them; a copy of a spell was not cast (CR 707.10).
fn lose_one_per_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let casts = g.history().casts_by(player).count() as i32;
    g.lose_life(player, casts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        A_PLAYER_CASTS_A_SPELL_ABOUT_THAT_PLAYER,
        lose_one_per_spell,
        "Whenever a player casts a spell, they lose 1 life for each spell they've cast this turn.",
    )],
    ..oracle::RUG_OF_SMOTHERING
};

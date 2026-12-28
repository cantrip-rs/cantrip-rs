use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever an opponent casts a spell, that player mills two cards." (CR 601.2i, 701.17a): the player who cast the spell mills,
/// not the controller.
fn that_player_mills_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        g.mill(player, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell),
        that_player_mills_two,
        "Whenever an opponent casts a spell, that player mills two cards.",
    )],
    ..oracle::MEMORY_EROSION
};

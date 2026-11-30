use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "That player mills that many cards" (CR 701.17a): the opponent who lost the life - the trigger's subject - mills the
/// amount of that one loss, which the trigger carries; a library with fewer cards mills what it has.
fn that_player_mills_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    g.mill(player, item.data[0]);
    Ok(())
}

/// "Whenever an opponent loses life, that player mills that many cards." One trigger for each opponent each time that
/// opponent loses life - damage (CR 120.3a), a loss effect, paid life (CR 119.4) or a life total set lower (CR 119.5) alike
/// (CR 603.2) - with that loss's amount.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::LIFE_CHANGE, triggers::opponent_loses_life),
        that_player_mills_that_many,
        "Whenever an opponent loses life, that player mills that many cards. (Damage causes loss of life.)",
    )],
    ..oracle::MINDCRANK
};

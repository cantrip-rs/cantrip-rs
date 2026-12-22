use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Target opponent exiles the top card of their library. Until end of turn, you may play that card." A land may be the turn's
/// land drop and a spell costs its mana (the ruling); unplayed, the card stays exiled.
fn exile_and_may_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = item.target(0).player() else { return Ok(()) };
    let grant = PlayGrant { lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    library::exile_top_may_play(g, opponent, 1, item.controller, grant);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U}, {Q}"),
        exile_and_may_play,
        "{1}{U}, {Q}: Target opponent exiles the top card of their library. Until end of turn, you may play that card.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::KNACKSAW_CLIQUE
};

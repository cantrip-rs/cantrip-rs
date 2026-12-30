use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "Each player returns all cards named Myr Servitor from their graveyard to the battlefield." (CR 201.2a, 101.4, 110.2a): every
/// player's such cards at once, each under its owner's control. The intervening "if" is the ability's condition, judged as it
/// resolves too (CR 603.4).
fn each_player_returns_them(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let mut returning: Vec<(ObjectId, PlayerId, bool, PlayerId)> = Vec::new();
    for player in g.state().apnap() {
        let named = g.state().graveyard_cards(player).filter(|&card| library::object_names(g, card).contains(&oracle::MYR_SERVITOR.name));
        returning.extend(named.map(|card| (card, player, false, player)));
    }
    g.put_all_onto_battlefield_by(&returning, &[])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        each_player_returns_them,
        "At the beginning of your upkeep, if this creature is on the battlefield, each player returns all cards named Myr Servitor from their graveyard to the battlefield.",
    )
    .condition(triggers::this_is_on_the_battlefield)],
    ..oracle::MYR_SERVITOR
};

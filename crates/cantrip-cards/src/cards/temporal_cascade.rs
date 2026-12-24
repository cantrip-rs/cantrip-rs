use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, shuffle_hands_and_graveyards_in};
use cantrip_oracle as oracle;

/// "Each player shuffles their hand and graveyard into their library." (CR 701.24a) This spell is still on the stack, so it is not
/// among the cards (CR 608.2n).
fn shuffle_in(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    shuffle_hands_and_graveyards_in(g, &players);
    Ok(())
}

static MODAL: ModalDef = entwine::modal(&[
    mode(shuffle_in, "Each player shuffles their hand and graveyard into their library."),
    mode(effects::each_player_draws::<7>, "Each player draws seven cards."),
]);

/// "Entwine {2}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{2}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {2} (choose both)"],
    ..oracle::TEMPORAL_CASCADE
};

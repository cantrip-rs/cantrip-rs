use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, transmute::transmute, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, each opponent loses 1 life for each creature they control." (CR 119.3): each opponent's count is
/// taken as the ability resolves, and the losses are made together (CR 101.4).
fn each_opponent_loses_1_for_each_creature_they_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let losses: Vec<(PlayerId, i32)> = opponents.into_iter().map(|opponent| (opponent, creatures_you_control(g, opponent) as i32)).collect();
    g.lose_life_together(&losses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            each_opponent_loses_1_for_each_creature_they_control,
            "When this creature enters, each opponent loses 1 life for each creature they control.",
        ),
        transmute(
            mana("{1}{B}{B}"),
            "Transmute {1}{B}{B} ({1}{B}{B}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)",
        ),
    ],
    ..oracle::NETHERBORN_PHALANX
};

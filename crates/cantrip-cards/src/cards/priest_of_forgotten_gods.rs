use cantrip_api::*;
use cantrip_mechanics::{each_of_players_sacrifices, targets};
use cantrip_oracle as oracle;

/// "Any number of target players each lose 2 life and sacrifice a creature of their choice. You add {B}{B} and draw a card."
/// The players still legal as it resolves (CR 608.2b) lose the life together and then sacrifice together (CR 101.4). With no
/// player targeted the mana and the card still come (its ruling).
fn drain_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let legal = targets::legal_players(g, item);
    let players: Vec<PlayerId> = g.state().apnap().filter(|p| legal.contains(p)).collect();
    let losses: Vec<(PlayerId, i32)> = players.iter().map(|&p| (p, 2)).collect();
    g.lose_life_together(&losses);
    each_of_players_sacrifices(g, &players, item.object, 1, |q, id| q.chars(id).is(CardType::Creature))?;
    g.end_sentence();
    g.add_mana(item.controller, Mana::B, 2);
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(sacrifice(2, targets::filters::another_creature)),
        drain_and_draw,
        "{T}, Sacrifice two other creatures: Any number of target players each lose 2 life and sacrifice a creature of their choice. You add {B}{B} and draw a card. (Activate only as an instant.)",
    )
    .targets(&[targets::PLAYER.between(0, TargetSpec::ANY_NUMBER).labelled("Players who each lose 2 life and sacrifice a creature")])
    .produces_mana()],
    ..oracle::PRIEST_OF_FORGOTTEN_GODS
};

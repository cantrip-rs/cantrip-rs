use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "For each nonland permanent, choose a player at random. Then each player gains control of each permanent for which they were chosen.
/// Untap those permanents." (CR 611.2a, 611.2c, 613.1b): any player still in the game, its controller included, picked anew for each
/// permanent, tokens and Auras too. They change hands at once (CR 603.2c), for good, and untap together.
fn scramble(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().turn_order_from(item.controller).collect();
    let permanents: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    let mut chosen: Vec<(ObjectId, PlayerId)> = Vec::with_capacity(permanents.len());
    for &permanent in &permanents {
        chosen.extend(library::random_of(g, &players).map(|player| (permanent, player)));
    }
    g.end_sentence();
    instruction(g, |g| {
        g.settle_once(&mut |g| {
            for &(permanent, player) in &chosen {
                g.gain_control(item.object, permanent, player, Duration::Indefinite);
            }
        });
    });
    g.end_sentence();
    g.untap_together(&permanents);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], scramble),
    ..oracle::SCRAMBLEVERSE
};

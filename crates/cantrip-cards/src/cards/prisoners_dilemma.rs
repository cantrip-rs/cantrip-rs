use cantrip_api::*;
use cantrip_mechanics::{choose, flashback, players};
use cantrip_oracle as oracle;

/// "Each opponent secretly chooses silence or snitch, then the choices are revealed. If each opponent chose silence, deals 4 damage
/// to each of them. If each opponent chose snitch, deals 8 damage to each of them. Otherwise, deals 12 damage to each opponent who
/// chose silence." The choices are made in turn order and shown together (CR 101.4); nobody votes, so an effect about voting
/// finds nothing here (CR 701.38c). Each is dealt its damage at the same time.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&player| player != item.controller).collect();
    let card = g.card_id(&CARD);
    let (mut silence, mut snitch) = (Vec::new(), Vec::new());
    players::each_in_secret(g, &opponents, |g, player| {
        match choose::option(g, player, item.object, card, 0..2)? {
            0 => silence.push(player),
            _ => snitch.push(player),
        }
        Ok(())
    })?;
    let (amount, hit) = if snitch.is_empty() {
        (4, silence)
    } else if silence.is_empty() {
        (8, snitch)
    } else {
        (12, silence)
    };
    let hits: Vec<_> = hit.into_iter().map(|player| (item.object, Target::Player(player), amount)).collect();
    g.damage_together(&hits);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    labels: &["silence", "snitch"],
    ways: &[flashback::way(cost("{5}{R}{R}"), "Flashback {5}{R}{R}")],
    ..oracle::PRISONERS_DILEMMA
};

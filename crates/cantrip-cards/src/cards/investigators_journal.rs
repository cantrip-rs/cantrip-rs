use cantrip_api::*;
use cantrip_mechanics::{choose, effects};
use cantrip_oracle as oracle;

/// "This artifact enters with a number of suspect counters on it equal to the greatest number of creatures a player controls" (CR
/// 614.1c, 122.6): of any player, its controller too, as the board is just before it enters; nobody is chosen (the ruling).
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let greatest = g.state().seats().map(|player| choose::creatures_of(g, player).len()).max().unwrap_or(0);
    entering.counters[CounterKind::Suspect as usize] += greatest as i32;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    abilities: &[
        ability(
            cost("{2}, {T}").and(remove_counters(CounterKind::Suspect, 1)),
            |g, item| effects::draw(g, item, 1),
            "{2}, {T}, Remove a suspect counter from this artifact: Draw a card.",
        ),
        ability(cost("{2}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{2}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::INVESTIGATORS_JOURNAL
};

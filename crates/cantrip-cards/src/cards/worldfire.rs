use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Exile all permanents. Exile all cards from all hands and graveyards. Each player's life total becomes 1." (CR 608.2c,
/// 406.2, 119.5): three sentences done in order, nothing resolving between them (the rulings). The permanents go in one move,
/// then the cards of every hand and graveyard in one, then every player's life total changes in one event; the spell itself
/// is still on the stack all through it.
fn worldfire(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let permanents: Vec<ObjectId> = g.state().battlefield().iter().copied().collect();
    g.exile_all(&permanents);
    g.end_sentence();
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut cards: Vec<ObjectId> = Vec::new();
    for &player in &players {
        cards.extend(g.state().hand_cards(player));
        cards.extend(g.state().graveyard_cards(player));
    }
    g.exile_all(&cards);
    g.end_sentence();
    let changes: Vec<Together> = players
        .iter()
        .map(|&player| Together::Life { player, amount: 1 - g.state().player(player).life })
        .collect();
    g.together(&changes);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], worldfire), ..oracle::WORLDFIRE };

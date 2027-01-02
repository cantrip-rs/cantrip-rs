use cantrip_api::*;
use cantrip_mechanics::{library, players, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Each player chooses a card name. Then each player reveals the top card of their library" (CR 201.4, 101.4, 701.20a): every
/// player names first, in turn order from the active player and knowing the names before theirs (CR 101.4b), then all reveal, and only then does each card move. A card that has the
/// name its player chose goes to their hand; any other goes on the bottom of their library.
fn each_player_names_then_reveals(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut names = Vec::new();
    players::each_in_turn(g, &players, |g, player| {
        let name = match g.ask(player, RequestKind::ChooseName {
            source: item.object, looked_at: Vec::new(), suggestion: None, kind: NameKind::ANY,
        })? {
            Answer::Name(name) => name,
            _ => None,
        };
        names.push((player, name));
        Ok(())
    })?;
    g.end_sentence();
    let mut revealed = Vec::new();
    for (player, name) in names {
        let Some(&card) = top_of_library(g, player, 1).first() else { continue };
        g.reveal(player, &[card]);
        revealed.push((player, card, name));
    }
    g.end_sentence();
    for (player, card, name) in revealed {
        if name.is_some_and(|name| library::object_has_name(g, card, name)) {
            g.return_to_hand_revealed(&[card]);
        } else {
            library::rest_to_bottom_in_random_order(g, player, &[card]);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        each_player_names_then_reveals,
        "Whenever this creature attacks, each player chooses a card name. Then each player reveals the top card of their library. If the card a player revealed has the name they chose, that player puts it into their hand. If it doesn't, that player puts it on the bottom of their library.",
    )],
    ..oracle::CONUNDRUM_SPHINX
};

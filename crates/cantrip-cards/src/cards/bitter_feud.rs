use cantrip_api::*;
use cantrip_mechanics::{choose, replacements};
use cantrip_oracle as oracle;

const VERB: &str = "is one of the two chosen players";

/// "As this enchantment enters, choose two players" (CR 614.12a, 607.2d): its controller chooses two different players of those in
/// the game, themselves among them if they like.
fn choose_two_players(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let Some(first) = choose::player(g, entering.controller, entering.object, players.clone(), VERB, 0)? else { return Ok(()) };
    let others = players.into_iter().filter(|&p| p != first).collect();
    if let Some(second) = choose::player(g, entering.controller, entering.object, others, VERB, 0)? {
        entering.chosen_player_pair = Some([first, second]);
    }
    Ok(())
}

/// "If a source controlled by one of the chosen players would deal damage to the other chosen player or a permanent that player
/// controls" (CR 614.1a, 120.3): any source, combat damage or not, of an amount above zero (CR 615.6).
fn one_chosen_player_would_damage_the_other(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Proposal::Damage(d) = proposal else { return false };
    let Some([first, second]) = q.state().chosen_player_pair(q.linked_to(asker)) else { return false };
    let dealer = q.controller(d.source);
    let dealt_to = match d.target {
        Target::Player(player) => player,
        recipient => match recipient.object() {
            Some(permanent) => q.controller(permanent),
            None => return false,
        },
    };
    d.amount > 0 && ((dealer, dealt_to) == (first, second) || (dealer, dealt_to) == (second, first))
}

pub static CARD: CardDef = CardDef {
    enters: Some(choose_two_players),
    replacements: &[replacement(
        ReplacementKind::Damage,
        one_chosen_player_would_damage_the_other,
        replacements::double_that_damage,
        "deals double that damage to that player or permanent instead",
    )],
    ..oracle::BITTER_FEUD
};

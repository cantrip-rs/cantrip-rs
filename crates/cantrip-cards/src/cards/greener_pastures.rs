use cantrip_api::*;
use cantrip_mechanics::{lands_you_control, tokens, triggers};
use cantrip_oracle as oracle;

/// "That player controls more lands than each other player": more than every other player still in the game, each compared with alone,
/// so a tie for the most is not more. The "if" is asked as the ability triggers and again as it resolves (CR 603.4, the 2004-10-04
/// ruling), so both use this.
fn controls_more_lands_than_each_other(q: &dyn Query, player: PlayerId) -> bool {
    let ours = lands_you_control(q, player);
    q.state().opponents(player).all(|opponent| lands_you_control(q, opponent) < ours)
}

/// "At the beginning of each player's upkeep, if that player controls more lands than each other player" (CR 503.1a): as
/// `triggers::each_players_upkeep`, but only while the player whose upkeep it is has more lands than each other player.
fn each_players_upkeep_if_most_lands(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::each_players_upkeep(q, me.source, event)?;
    controls_more_lands_than_each_other(q, q.state().turn.active).then_some(fired)
}

/// "the player creates a 1/1 green Saproling creature token": the player whose upkeep it is, the "if" checked again as it
/// resolves (CR 608.2h, 603.4). Not `tokens::create_a_saproling`, which gives the token to the ability's controller.
fn that_player_creates_a_saproling(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    if controls_more_lands_than_each_other(g, player) {
        tokens::create(g, player, &tokens::SAPROLING, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::STEP_BEGAN, each_players_upkeep_if_most_lands),
        that_player_creates_a_saproling,
        "At the beginning of each player's upkeep, if that player controls more lands than each other player, the player creates a 1/1 green Saproling creature token.",
    )],
    ..oracle::GREENER_PASTURES
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];

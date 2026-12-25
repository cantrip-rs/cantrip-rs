use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library};
use cantrip_oracle as oracle;

/// "As this artifact enters, choose an opponent and a card name other than a basic land card name" (CR 614.12a, 201.4).
fn choose_an_opponent_and_a_card_name(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let opponents = g.state().opponents(entering.controller).collect();
    entering.chosen_player = choose::player(g, entering.controller, entering.object, opponents, "reveals each card they draw", 0)?;
    effects::enters_with_a_chosen_name(g, entering, NameKind::OTHER_THAN_BASIC_LAND)
}

fn is_the_chosen_player(q: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    q.state().chosen_player(q.linked_to(asker)) == Some(player)
}

/// "When the chosen player draws a card with the chosen name" (CR 201.2a, 607.2d): about that player.
fn the_chosen_player_draws_the_chosen_name(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Drew { player, card, .. } = event else { return None };
    if is_the_chosen_player(q, me, *player) && q.state().chosen_card(q.linked_to(me)).is_some_and(|name| library::object_has_name(q, *card, name)) {
        Fired::about(Target::Player(*player))
    } else {
        None
    }
}

/// "Sacrifice this artifact. If you do, this artifact deals 10 damage to that player" (CR 608.2c, 608.2h): nothing if it could not be
/// sacrificed.
fn sacrifice_this_to_deal_ten(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.sacrifice(item.controller, &[item.object]).is_empty() {
        g.damage_together(&[(item.object, item.subject, 10)]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(choose_an_opponent_and_a_card_name),
    // "The chosen player reveals each card they draw."
    play_rules: &[PlayRule::RevealsCardsDrawn(is_the_chosen_player)],
    abilities: &[triggered(
        when_asked(EventMask::DREW, the_chosen_player_draws_the_chosen_name),
        sacrifice_this_to_deal_ten,
        "When the chosen player draws a card with the chosen name, sacrifice this artifact. If you do, this artifact deals 10 damage to that player.",
    )],
    ..oracle::BOOBY_TRAP
};

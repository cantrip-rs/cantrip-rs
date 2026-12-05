use cantrip_api::*;
use cantrip_mechanics::library::exile_top_may_play;
use cantrip_oracle as oracle;

/// "They can't play cards from their hand" (CR 611.2c, 109.5, 400.3), one rule for each player, the one its words name
/// (`about`): the cards in that player's own hand as the rule is read, so one drawn later is covered too and one that left the
/// hand is not. The rule binds that player alone (`LastingRuleKind::CantBePlayed`), so a card another effect lets them play
/// from another player's hand (Sen Triplets) is not barred - that hand is not theirs, and its own owner's rule binds only its
/// owner.
fn card_in_their_hand(q: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    matches!(about, Target::Player(player) if q.state().obj(id).zone == Zone::hand(player))
}

/// "Each player exiles the top seven cards of their library. Until your next turn, players may play cards they exiled this way,
/// and they can't play cards from their hand." (CR 406, 305.1, 601.3, 611.2a): one instruction, in turn order from the active
/// player (CR 101.4). Each player's exiled cards are playable by that player (their owner, as each exiled their own top cards)
/// until the next turn of the ability's controller begins - wherever their own turns fall in between - and the hand rule, one
/// for each player as it resolves, lasts as long. A land among them is played as a land play, under the ordinary rules (CR
/// 305.2). The exiled cards stay in exile unplayable once the permission ends.
fn each_player_exiles_seven_and_plays_only_those(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let until = Duration::UntilNextTurnOf(item.controller);
    let grant = PlayGrant { lands: true, expiry: Expiry::UntilNextTurnOf(item.controller), ..PlayGrant::CAST };
    let players: Vec<PlayerId> = g.state().apnap().collect();
    instruction(g, |g| {
        for &player in &players {
            exile_top_may_play(g, player, 7, player, grant);
        }
    });
    g.end_sentence();
    instruction(g, |g| {
        for player in players {
            g.add_lasting_rule(item, 0, Target::Player(player), until);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(EXILE_THIS),
        each_player_exiles_seven_and_plays_only_those,
        "{T}, Exile this artifact: Each player exiles the top seven cards of their library. Until your next turn, players may play cards they exiled this way, and they can't play cards from their hand. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    lasting_rules: &[LastingRule { text: "Until your next turn, players can't play cards from their hand.", rule: LastingRuleKind::CantBePlayed, applies: card_in_their_hand }],
    ..oracle::MEMORY_VESSEL
};

use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "{2}, {T}: Exile the top card of your library. Until end of turn, you may play that card. Put a brick counter on this
/// artifact" (CR 406.2, 305.1, 601.3, 122.1): the card is exiled and playable this turn at its ordinary cost, a land among it
/// under the land-play rules; the brick counter goes on the artifact after the exile, whatever became of the card.
fn exile_top_play_this_turn_and_add_brick(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::exile_top_card_play_this_turn(g, item)?;
    g.end_sentence();
    g.add_counters(item.object, CounterKind::Brick, 1);
    Ok(())
}

/// "Exile the top card of your library. Until end of turn, you may play that card without paying its mana cost" (CR 118.9, 601.3),
/// a land among it under the land-play rules (CR 305.2), as `Mind's Desire` grants it.
fn exile_top_play_free_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let grant = PlayGrant { instead: Some(ManaCost::ZERO), lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    library::exile_top_may_play(g, item.controller, 1, item.controller, grant);
    Ok(())
}

/// "Activate only if there are three or more brick counters on this artifact" (CR 602.5): the condition is read from the
/// artifact's own counters as the ability is activated.
fn three_or_more_brick_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).counters(CounterKind::Brick) >= 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}, {T}"),
            exile_top_play_this_turn_and_add_brick,
            "{2}, {T}: Exile the top card of your library. Until end of turn, you may play that card. Put a brick counter on this artifact.",
        ),
        ability(
            TAP,
            exile_top_play_free_this_turn,
            "{T}: Exile the top card of your library. Until end of turn, you may play that card without paying its mana cost. Activate only if there are three or more brick counters on this artifact.",
        )
        .condition(three_or_more_brick_counters),
    ],
    ..oracle::ORACLES_VAULT
};

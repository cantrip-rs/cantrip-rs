use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "If that spell doesn't target a creature you control, it costs {8} more to cast this way" (CR 601.2f, 115.1): read with the
/// targets announced; one creature you control among them is enough, and a spell with no targets costs {8} more.
fn eight_more_unless_it_targets_your_creature(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, chosen: &[Target]) -> CostDelta {
    let yours = |t: &Target| matches!(*t, Target::Object(id) if targets::permanent(q, id) && q.chars(id).is(CardType::Creature) && q.controller(id) == player);
    if chosen.iter().any(yours) { CostDelta::NONE } else { CostDelta::more(8) }
}

/// "You may cast target instant or sorcery card from your graveyard this turn." (CR 601.3, 611.2a): for its costs, at the time its
/// type allows. "If that spell would be put into your graveyard, exile it instead" (CR 614.1a).
fn you_may_cast_target_card_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let grant = PlayGrant {
        expiry: Expiry::EndOfTurn,
        exile_instead: ExileInstead::Spell,
        cost_change: Some((item.ability.card, 0)),
        ..PlayGrant::CAST
    };
    g.allow_play(card, item.controller, grant);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{0}"),
        you_may_cast_target_card_this_turn,
        "{0}: You may cast target instant or sorcery card from your graveyard this turn. If that spell doesn't target a creature you control, it costs {8} more to cast this way. If that spell would be put into your graveyard, exile it instead. Activate only once each turn.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD])
    .once_each_turn()],
    lasting_cost_changes: &[LastingCostChange {
        text: "If that spell doesn't target a creature you control, it costs {8} more to cast this way.",
        change: eight_more_unless_it_targets_your_creature,
        next: None,
    }],
    ..oracle::MAVINDA_STUDENTS_ADVOCATE
};

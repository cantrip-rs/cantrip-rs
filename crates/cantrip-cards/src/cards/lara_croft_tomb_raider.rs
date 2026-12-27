use cantrip_api::*;
use cantrip_mechanics::{raid, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Target legendary artifact card or legendary land card from a graveyard" (CR 115.1): any player's.
fn legendary_artifact_or_land_card_in_a_graveyard(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &[CardType::Artifact, CardType::Land]) && matches!(t, Target::Object(id) if q.chars(id).supertypes.legendary)
}

/// "Exile [the target] and put a discovery counter on it. You may play a card from exile with a discovery counter on it this turn."
/// The permission is given with no target too, and is for one card, any that has the counter as it is played: one exiled on
/// an earlier turn, or by another Lara Croft.
fn exile_and_explore(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = targets::object(g, item, 0) {
        let exiled = g.exile(card);
        if g.obj(exiled).zone.is(ZoneKind::Exile) {
            g.add_counters_by(item.controller, exiled, CounterKind::Discovery, 1);
        }
    }
    g.give_a_way_this_turn(item, item.controller, 0, true);
    Ok(())
}

/// What "a card from exile with a discovery counter on it" costs to play: a spell its mana cost, a land,
/// which has none, nothing but the land play (CR 305.1).
fn with_a_discovery_counter(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    if player != asker.controller || q.obj(card).counters(CounterKind::Discovery) == 0 {
        return None;
    }
    Some(Cost::mana(q.card(q.chars(card).card).cost))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            exile_and_explore,
            "Whenever Lara Croft attacks, exile up to one target legendary artifact card or legendary land card from a graveyard and put a discovery counter on it. You may play a card from exile with a discovery counter on it this turn.",
        )
        .targets(&[target(legendary_artifact_or_land_card_in_a_graveyard).optional()]),
        triggered(triggers::END_OF_COMBAT, tokens::create_a_treasure, "Raid — At end of combat on your turn, if you attacked this turn, create a Treasure token.")
            // Asked as combat ends and as this resolves (CR 603.4). It is your turn if you attacked in it (CR 508.1).
            .condition(raid::you_attacked_this_turn),
    ],
    lasting_ways: &[GrantedWay {
        text: "You may play a card from exile with a discovery counter on it this turn.",
        cost: with_a_discovery_counter,
        from: ZoneKind::Exile,
        lands: true,
        permission: true,
        ..GrantedWay::CAST
    }],
    ..oracle::LARA_CROFT_TOMB_RAIDER
};

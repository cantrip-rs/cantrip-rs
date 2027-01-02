use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Target non-Island land they control of their choice" (CR 115.1, 603.3d): "Island" read through the words of this artifact's
/// text (CR 612.2), "they" the player whose upkeep it is, the trigger's subject.
fn non_island_land_that_player_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let island = q.words(asker.source).subtype(Subtype::Island);
    matches!(t, Target::Object(id) if targets::controlled_by_that_player(q, id) && q.chars(id).is(CardType::Land) && !q.chars(id).has_subtype(island))
}

/// "That player puts a flood counter on target non-Island land ... That land is an Island for as long as it has a flood counter
/// on it." (CR 122.6, 305.7, 611.2b): the player's counters; the type replaces the land's others and its abilities, and lasts
/// as long as the counter, this artifact gone or not (the rulings). Never begins if no flood counter is on it.
fn flood(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters_by(player, land, CounterKind::Flood, 1);
    let island = g.words(item.object).subtype(Subtype::Island);
    g.add_effect(item.object, land, EffectKind::SetLandType(island), Duration::WhileCounter(CounterKind::Flood));
    Ok(())
}

/// The lands on the battlefield, whoever controls them.
fn lands(q: &dyn Query) -> impl Iterator<Item = ObjectId> + '_ {
    q.state().battlefield().iter().copied().filter(move |&id| q.is_on_battlefield(id) && q.chars(id).is(CardType::Land))
}

/// "If all lands on the battlefield are Islands" (CR 603.4): true with no lands.
fn all_lands_are_islands(q: &dyn Query, asker: &Asker) -> bool {
    let island = q.words(asker.source).subtype(Subtype::Island);
    lands(q).all(|id| q.chars(id).has_subtype(island))
}

/// "Remove all flood counters from them." (CR 122.1, 101.4)
fn drain(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let flooded: Vec<(ObjectId, i32)> =
        lands(g).map(|id| (id, g.obj(id).counters(CounterKind::Flood))).filter(|&(_, n)| n > 0).collect();
    for (land, n) in flooded {
        g.remove_counters(land, CounterKind::Flood, n);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EACH_PLAYERS_UPKEEP,
            flood,
            "At the beginning of each player's upkeep, that player puts a flood counter on target non-Island land they control of their choice. That land is an Island for as long as it has a flood counter on it.",
        )
        .targets(&[target(non_island_land_that_player_controls)])
        .subject_chooses_targets(),
        triggered(
            triggers::EACH_END_STEP,
            drain,
            "At the beginning of each end step, if all lands on the battlefield are Islands, remove all flood counters from them.",
        )
        .condition(all_lands_are_islands),
    ],
    ..oracle::QUICKSILVER_FOUNTAIN
};

use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::modified::is_modified;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// "Modified" (CR 700.9) for a creature you control, as a sacrifice's filter reads it when the cost is paid.
fn modified_creature_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.controller(id) == asker.controller && is_modified(q, id)
}

/// "You may put a cell counter on target creature" (CR 608.2d, 122.1): a choice made as the ability resolves.
fn may_put_a_cell_counter_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if ask_may(g, item.controller, item.object, Purpose::PutCounters(CounterKind::Cell, 1))? {
        g.add_counters(creature, CounterKind::Cell, 1);
    }
    Ok(())
}

/// "Until end of turn, each modified creature you control has base power and toughness 7/5" (CR 613.4b, 611.2c): the creatures
/// that are modified as this resolves, the counter just put on included, each get a layer 7b setting effect for the turn.
fn each_modified_creature_you_control_is_7_5(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let modified: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature) && is_modified(g, id)).collect();
    instruction(g, |g| {
        for id in modified {
            g.add_effect(item.object, id, EffectKind::SetPt(7, 5), Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// "Whenever Sephiroth attacks, you may put a cell counter on target creature. Until end of turn, each modified creature you control
/// has base power and toughness 7/5." The second sentence happens whether or not the counter is put, but not if the target is no
/// longer legal: the whole ability does nothing then (CR 608.2b).
fn jenova_cells(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_put_a_cell_counter_on_target(g, item)?;
    g.end_sentence();
    each_modified_creature_you_control_is_7_5(g, item)
}

/// "Return this card from your graveyard to the battlefield tapped" (CR 400.7): the ability's own source, put onto the battlefield
/// tapped under its controller; nothing if it is no longer the object the ability came from (the core skips a card that changed zones).
fn return_this_card_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.put_onto_battlefield(item.object, item.controller, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ATTACKS, jenova_cells, "Whenever Sephiroth attacks, you may put a cell counter on target creature. Until end of turn, each modified creature you control has base power and toughness 7/5.")
            .targets(&[targets::CREATURE]),
        // The Reunion works only from the graveyard (CR 113.6m), where the card is not a creature.
        ability(
            cost("{3}").and(sacrifice(1, modified_creature_you_control)),
            return_this_card_tapped,
            "{3}, Sacrifice a modified creature: Return this card from your graveyard to the battlefield tapped.",
        )
        .from(ZoneKind::Graveyard),
    ],
    ..oracle::SEPHIROTH_FALLEN_HERO
};

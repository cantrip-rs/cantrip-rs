use cantrip_api::*;
use cantrip_mechanics::{effects::remove_all_counters, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Remove all counters from target creature. It can't have counters put on it for as long as this creature remains on the
/// battlefield" (CR 611.2b): the second never begins where this creature has left by then.
fn cleanse_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    remove_all_counters(g, creature);
    g.end_sentence();
    g.add_effect(item.object, creature, EffectKind::CantHaveCounters, Duration::WhileSourceOnBattlefield);
    Ok(())
}

/// "Target opponent loses all counters. That player can't get counters for as long as this creature remains on the battlefield."
fn cleanse_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    for kind in PlayerCounter::ALL {
        let has = kind.on(g.state().player(player));
        g.remove_player_counters(player, kind, has);
    }
    g.end_sentence();
    g.add_player_effect(item.controller, item.object, EffectKind::PlayerCantGetCounters(player), Duration::WhileSourceOnBattlefield);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(cleanse_creature, "Remove all counters from target creature. It can't have counters put on it for as long as this creature remains on the battlefield.")
        .targets(&[targets::CREATURE]),
    mode(cleanse_opponent, "Target opponent loses all counters. That player can't get counters for as long as this creature remains on the battlefield.")
        .targets(&[targets::OPPONENT]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(THIS_ENTERS, &MODAL, "When this creature enters, choose one \u{2014}\n\u{2022} Remove all counters from target creature. It can't have counters put on it for as long as this creature remains on the battlefield.\n\u{2022} Target opponent loses all counters. That player can't get counters for as long as this creature remains on the battlefield.")],
    ..oracle::SUNCLEANSER
};

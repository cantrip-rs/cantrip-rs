use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, targets, triggers};
use cantrip_oracle as oracle;

/// "Put a rust counter on each artifact target opponent controls. Then destroy each artifact with mana value less than or equal to the
/// number of rust counters on it. Artifacts destroyed this way can't be regenerated." (CR 122.1, 701.8a): every artifact is looked at,
/// whoever controls it, so one of mana value 0 is destroyed with no counter on it.
fn rust_and_destroy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(opponent) = g.state().target(item, 0) else { return Ok(()) };
    let artifact = |g: &dyn Game, id: ObjectId| g.chars(id).is(CardType::Artifact);
    let rusting: Vec<_> = g.permanents_of(opponent).into_iter().filter(|&id| artifact(g, id)).map(|id| (id, CounterKind::Rust, 1)).collect();
    g.add_counters_together(&rusting);
    g.end_sentence();
    let rusted_through: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| artifact(g, id) && i64::from(g.mana_value(id)) <= i64::from(g.obj(id).counters(CounterKind::Rust)))
        .collect();
    g.destroy_all_no_regen(&rusted_through);
    Ok(())
}

/// "Remove all rust counters from all permanents" (CR 122.1), whatever put them there.
fn remove_all_rust(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let permanents = g.state().battlefield().to_vec();
    for id in permanents {
        let rust = i32::from(g.obj(id).counters(CounterKind::Rust));
        if rust > 0 {
            g.remove_counters(id, CounterKind::Rust, rust);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{1}")),
            "Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(triggers::YOUR_UPKEEP, rust_and_destroy, "At the beginning of your upkeep, put a rust counter on each artifact target opponent controls. Then destroy each artifact with mana value less than or equal to the number of rust counters on it. Artifacts destroyed this way can't be regenerated.").targets(&[targets::OPPONENT]),
        triggered(triggers::THIS_LEAVES, remove_all_rust, "When this enchantment leaves the battlefield, remove all rust counters from all permanents."),
    ],
    ..oracle::CORROSION
};

use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{detain, targets};
use cantrip_oracle as oracle;

/// "Until your next turn, spells your opponents cast cost {1} more to cast." (CR 601.2f, 611.2a): a cost change for each player
/// who is an opponent as the ability resolves, whether or not this creature stays on the battlefield.
fn tax(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    instruction(g, |g| {
        for player in opponents {
            let kind = EffectKind::SpellCostChange { card: item.ability.card, index: 0, player, value: 0 };
            g.add_player_effect(item.controller, item.object, kind, Duration::UntilNextTurnOf(item.controller));
        }
    });
    Ok(())
}

/// A lasting cost change is asked about spells alone (`LastingCostChange`), so activated abilities cost what they did.
fn spells_cost_one_more(_: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::more(1)
}

static MODES: ModalDef = modes(&[
    mode(tax, "Tax — Until your next turn, spells your opponents cast cost {1} more to cast."),
    mode(detain::detain_targets, "Arrest — Detain target creature an opponent controls.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        THIS_ENTERS,
        &MODES,
        "When this creature enters, choose one — Tax — Until your next turn, spells your opponents cast cost {1} more to cast; or Arrest — Detain target creature an opponent controls.",
    )],
    lasting_cost_changes: &[LastingCostChange {
        text: "Spells you cast cost {1} more to cast until the next turn of Tax Collector's controller.",
        change: spells_cost_one_more,
        next: None,
    }],
    ..oracle::TAX_COLLECTOR
};

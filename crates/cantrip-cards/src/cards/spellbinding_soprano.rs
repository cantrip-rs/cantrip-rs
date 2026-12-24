use cantrip_api::*;
use cantrip_mechanics::{encore, library, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, instant and sorcery spells you cast this turn cost {1} less to cast" (CR 611.2c, 601.2f): the effect
/// is made for the player and lasts the turn whether or not the Soprano stays on the battlefield.
fn your_instants_and_sorceries_cost_one_less_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.spells_cost_this_turn(item, item.controller, 0);
    Ok(())
}

/// The generic part only: a reduction never takes off a colored symbol (CR 118.7a). An ability's cost is not a spell's.
fn instants_and_sorceries_less(q: &dyn Query, _: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(spell) if library::instant_or_sorcery_card(q, spell) => CostDelta::less(1),
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            your_instants_and_sorceries_cost_one_less_this_turn,
            "Whenever this creature attacks, instant and sorcery spells you cast this turn cost {1} less to cast.",
        ),
        encore::ability(
            mana("{3}{R}"),
            "Encore {3}{R} ({3}{R}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    lasting_cost_changes: &[LastingCostChange {
        text: "Instant and sorcery spells you cast this turn cost {1} less to cast.",
        change: instants_and_sorceries_less,
        next: None,
    }],
    ..oracle::SPELLBINDING_SOPRANO
};

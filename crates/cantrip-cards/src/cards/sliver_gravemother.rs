use cantrip_api::*;
use cantrip_mechanics::{encore, lands, statics};
use cantrip_oracle as oracle;

/// "Slivers you control" of the "legend rule" (CR 704.5j).
fn sliver_you_control(q: &dyn Query, asker: &Asker, legend: ObjectId) -> bool {
    q.controller(legend) == asker.controller && q.chars(legend).has_subtype(q.words(asker.source).subtype(Subtype::Sliver))
}

fn sliver_creature_card_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).zone == Zone::graveyard(q.controller(source))
        && statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>(q, source, affected, so_far)
}

/// "Encore {X}, where X is its mana value" (CR 107.3c, 202.3): {X} is read from the card with the ability as it is activated.
fn its_mana_value(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::more(q.mana_value(asker.source))
}

pub static CARD: CardDef = CardDef {
    legend_rule_exempt: &[sliver_you_control],
    statics: &[static_ability(
        Layer::Ability,
        sliver_creature_card_in_your_graveyard,
        statics::has_delayed_ability::<1>,
        "Each Sliver creature card in your graveyard has encore {X}, where X is its mana value.",
    )
    .everywhere()],
    abilities: &[encore::ability(mana("{5}"), "Encore {5}")],
    delayed: &[encore::SACRIFICE, encore::ability(ManaCost::ZERO, "encore {X}, where X is its mana value").cost_change(its_mana_value)],
    ..oracle::SLIVER_GRAVEMOTHER
};

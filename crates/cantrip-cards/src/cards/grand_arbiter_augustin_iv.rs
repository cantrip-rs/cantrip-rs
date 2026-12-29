use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_oracle as oracle;

/// "Spells your opponents cast cost {1} more to cast." (CR 601.2f, 118.7).
fn opponents_spells_cost_more(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(_) if player != q.controller(source) => CostDelta::more(1),
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef {
    // A spell that is white and blue is reduced by each (ruling 2006-05-01); generic mana only (CR 118.7a).
    cost_changes: &[
        cost_reduction::colored_spells_you_cast_cost_one_less::<{ cost_reduction::color(Color::White) }>,
        cost_reduction::colored_spells_you_cast_cost_one_less::<{ cost_reduction::color(Color::Blue) }>,
        opponents_spells_cost_more,
    ],
    ..oracle::GRAND_ARBITER_AUGUSTIN_IV
};

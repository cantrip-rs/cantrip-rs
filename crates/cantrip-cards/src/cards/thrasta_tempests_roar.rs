use cantrip_api::*;
use cantrip_mechanics::history::{itself_while_it_entered_this_turn, spells_cast_this_turn};
use cantrip_mechanics::statics::have_hexproof;
use cantrip_oracle as oracle;

/// "This spell costs {3} less to cast for each other spell cast this turn" (CR 601.2f): whoever cast them, and whatever became of
/// them. This one is not cast yet as its cost is determined (CR 601.2i), so none is subtracted.
fn three_less_for_each_other_spell(q: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(3 * spells_cast_this_turn(q) as u32)
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Trample, Keyword::Haste, Keyword::TrampleOverPlaneswalkers]),
    own_cost_changes: &[three_less_for_each_other_spell],
    statics: &[static_ability(
        Layer::Ability,
        itself_while_it_entered_this_turn,
        have_hexproof,
        "Thrasta has hexproof as long as it entered this turn.",
    )],
    ..oracle::THRASTA_TEMPESTS_ROAR
};

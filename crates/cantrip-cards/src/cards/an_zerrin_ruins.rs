use cantrip_api::*;
use cantrip_mechanics::chosen_type::enters_choosing_a_creature_type;
use cantrip_oracle as oracle;

/// "Creatures of the chosen type don't untap during their controllers' untap steps" (CR 502.3), whoever controls them. With no
/// type chosen every creature untaps (CR 607.5a).
fn creatures_of_chosen_type_dont_untap(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let Some(chosen) = q.state().chosen_subtype(q.linked_to(asker)) else { return false };
    let chars = q.chars(id);
    chars.is(CardType::Creature) && chars.has_subtype(chosen)
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    untap_bans: &[creatures_of_chosen_type_dont_untap],
    ..oracle::AN_ZERRIN_RUINS
};

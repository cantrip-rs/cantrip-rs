use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, lands, statics, targets};
use cantrip_oracle as oracle;

/// "Equipment or Vehicle card from your graveyard" (CR 115.1, 205.3g): either subtype, in the asker's own graveyard.
fn equipment_or_vehicle_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Equipment, Subtype::Vehicle])
}

pub static CARD: CardDef = CardDef {
    // "Equipment and Vehicle spells you cast cost {1} less to cast." (CR 601.2f, 118.7a): either subtype, or both, once.
    cost_changes: &[cost_reduction::either_subtype_spells_you_cast::<1, { lands::sub(Subtype::Equipment) }, { lands::sub(Subtype::Vehicle) }>],
    // "Jump — During your turn, Cid has flying." (CR 207.2d, 604.1, 613.1f)
    statics: &[static_ability(Layer::Ability, statics::itself_during_your_turn, statics::have_flying, "Jump \u{2014} During your turn, Cid has flying.")],
    // "{2}, {T}: Return target Equipment or Vehicle card from your graveyard to your hand."
    abilities: &[ability(cost("{2}").and(TAP), effects::return_first_target_to_hand,
        "{2}, {T}: Return target Equipment or Vehicle card from your graveyard to your hand.")
        .targets(&[target(equipment_or_vehicle_card)])],
    ..oracle::CID_FREEFLIER_PILOT
};

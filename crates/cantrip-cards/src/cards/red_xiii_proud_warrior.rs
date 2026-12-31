use cantrip_api::*;
use cantrip_mechanics::modified::is_modified_in_layers;
use cantrip_mechanics::statics::{have_vigilance_and_trample, other_creatures_you_control};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Other modified creatures you control" (CR 700.9, 613.1f): every creature but this one that its controller controls and
/// that is modified as the earlier layers left it. Re-asked on every pass, so the keywords come and go with the
/// modifications.
fn other_modified_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    other_creatures_you_control(q, source, affected, so_far) && is_modified_in_layers(q, affected)
}

pub static CARD: CardDef = CardDef {
    // "Other modified creatures you control have vigilance and trample." (CR 604.1)
    statics: &[static_ability(
        Layer::Ability,
        other_modified_creatures_you_control,
        have_vigilance_and_trample,
        "Other modified creatures you control have vigilance and trample. (Equipment, Auras you control, and counters are modifications.)",
    )],
    // "Cosmo Memory — When Red XIII enters, return target Aura or Equipment card from your graveyard to your hand." (CR 603.6a)
    abilities: &[triggered(
        THIS_ENTERS,
        effects::return_first_target_to_hand,
        "Cosmo Memory — When Red XIII enters, return target Aura or Equipment card from your graveyard to your hand.",
    )
    .targets(&[target(targets::aura_or_equipment_card_in_your_graveyard)])],
    ..oracle::RED_XIII_PROUD_WARRIOR
};

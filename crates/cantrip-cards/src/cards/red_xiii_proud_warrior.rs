use cantrip_api::*;
use cantrip_mechanics::modified::is_modified_in_layers;
use cantrip_mechanics::statics::other_creatures_you_control;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Other modified creatures you control" (CR 700.9, 613.1f): every creature but this one that its controller controls and
/// that is modified as the earlier layers left it. Re-asked on every pass, so the keywords come and go with the
/// modifications.
fn other_modified_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    other_creatures_you_control(q, source, affected, so_far) && is_modified_in_layers(q, affected)
}

/// "... have vigilance and trample" (CR 702.20, 702.19, 613.1f): both in the one layer-6 effect.
fn have_vigilance_and_trample(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Vigilance).with(Keyword::Trample);
}

/// "Target Aura or Equipment card from your graveyard" (CR 115.1, 303.4, 301.5).
fn aura_or_equipment_card(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Aura, Subtype::Equipment])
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
    .targets(&[target(aura_or_equipment_card)])],
    ..oracle::RED_XIII_PROUD_WARRIOR
};

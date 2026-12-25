use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Target Equipment card from your graveyard" (CR 115.1).
fn equipment_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    cantrip_mechanics::targets::card_in_your_graveyard(q, asker, t, &[CardType::Artifact])
        && matches!(t, Target::Object(id) if q.chars(id).has_subtype(Subtype::Equipment))
}

/// "During your turn, you may activate equip abilities any time you could cast an instant" (CR 702.6a, 602.5d).
fn instant_equip(q: &dyn Query, asker: &Asker, source: ObjectId, index: u8, activator: PlayerId) -> bool {
    q.state().turn.active == asker.controller && statics::equip_ability_you_activate(q, asker, source, index, activator)
}

/// "You may pay {0} rather than pay the equip cost of the first equip ability you activate during each of your turns"
/// (CR 118.9, 602.2b): the first counted over every equip ability they activated this turn, with or without this there.
fn free_first_equip(q: &dyn Query, asker: &Asker, activator: PlayerId, _: ObjectId, def: &ActivatedDef) -> Option<ManaCost> {
    if !def.equip || activator != asker.controller || q.state().turn.active != asker.controller {
        return None;
    }
    if cantrip_mechanics::history::activated_an_equip_ability_this_turn(q, activator) { None } else { Some(ManaCost::ZERO) }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::return_first_target_to_battlefield, "When this enchantment enters, return target Equipment card from your graveyard to the battlefield.")
        .targets(&[target(equipment_in_your_graveyard)])],
    instant_activation: &[instant_equip],
    ability_alternatives: &[free_first_equip],
    ..oracle::FORGE_ANEW
};

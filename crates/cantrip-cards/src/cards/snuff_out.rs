use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "If you control a Swamp" (CR 118.9): a permanent with the Swamp land type, whatever its name.
fn control_a_swamp(q: &dyn Query, asker: &Asker) -> bool {
    q.state().battlefield().iter().any(|&id| q.controller(id) == asker.controller && q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Swamp)))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBLACK_CREATURE], effects::destroy_first_target_no_regen),
    ways: &[way(Cost::pay_life(4), ZoneKind::Hand, "Pay 4 life")
        .condition(control_a_swamp)],
    ..oracle::SNUFF_OUT
};

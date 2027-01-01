use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "If X is 5 or more" (CR 107.3a): the X chosen as it was cast, kept on the spell (a copy has its original's, CR 707.10),
/// whatever was paid and whatever damage is dealt (the ruling).
fn x_is_five_or_more(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).x >= 5
}

/// "... and the damage can't be prevented" (CR 615.12, 113.6): this spell's own damage only.
fn this_spells_damage_cant_be_prevented(q: &dyn Query, asker: &Asker, source: ObjectId, _: Target, _: bool) -> bool {
    source == asker.source && x_is_five_or_more(q, asker)
}

/// "Banefire deals X damage to any target. If X is 5 or more, this spell can't be countered and the damage can't be prevented."
/// (CR 101.2, 115.4, 120.3)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target_x),
    uncounterable_if: &[x_is_five_or_more],
    unpreventable_damage: &[this_spells_damage_cant_be_prevented],
    ..oracle::BANEFIRE
};

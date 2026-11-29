use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "If you control a commander" (CR 903.3d): a permanent on the battlefield that is a commander, under the caster's
/// control - whoever owns it (the ruling: "it doesn't matter whose commander you control"). A commander in the command zone
/// is not controlled, a copy of one is no commander (CR 707.2), and a merged permanent with a commander among its
/// components is one (CR 903.3c), as `Obj::commander` keeps it. Asked as the spell is announced (CR 601.2b).
fn controls_a_commander(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| q.obj(id).commander)
}

/// "If you control a commander, you may cast this spell without paying its mana cost." (CR 118.9, 601.2b): an alternative
/// cost naming no zone. "Counter target noncreature spell." (CR 701.6a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONCREATURE_SPELL], effects::counter_first_target),
    ways: &[way(Cost::NONE, ZoneKind::Hand, "Without paying its mana cost")
        .condition(controls_a_commander)],
    ..oracle::FIERCE_GUARDIANSHIP
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Multicolored spell": a spell on the stack of two or more colors (CR 105.2b).
fn multicolored_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).colors.0.count_ones() >= 2)
}

/// "Multicolored permanent": a permanent of two or more colors (CR 105.2b).
fn multicolored_permanent(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.chars(id).colors.0.count_ones() >= 2)
}

/// "Choose one — • Counter target multicolored spell. • Destroy target multicolored permanent." (CR 700.2)
static MODES: ModalDef = modes(&[
    mode(effects::counter_first_target, "Counter target multicolored spell.").targets(&[target(multicolored_spell)]),
    mode(effects::destroy_first_target, "Destroy target multicolored permanent.").targets(&[target(multicolored_permanent)]),
])
.choose(1, 1);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODES),
    ..oracle::NULL_ELEMENTAL_BLAST
};

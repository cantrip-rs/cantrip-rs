use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// An artifact spell on the stack (CR 115.1a, 112.1).
fn artifact_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Artifact))
}

/// Choose one (CR 700.2): counter target artifact spell, or return target artifact to its owner's hand (CR 400.3).
static MODAL: ModalDef = modes(&[
    mode(effects::counter_first_target, "Counter target artifact spell.").targets(&[target(artifact_spell)]),
    mode(effects::return_first_target_to_hand, "Return target artifact to its owner's hand.").targets(&[targets::ARTIFACT]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::STEEL_SABOTAGE };

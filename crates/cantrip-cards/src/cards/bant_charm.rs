use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "Target instant spell" (CR 115.1a, 112.1).
fn instant_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Instant))
}

/// "Choose one — Destroy target artifact; put target creature on the bottom of its owner's library; or counter target
/// instant spell." (CR 700.2, 701.8a, 400.3, 701.6a).
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(library::put_first_target_on_the_bottom, "Put target creature on the bottom of its owner's library.")
        .targets(&[targets::CREATURE]),
    mode(effects::counter_first_target, "Counter target instant spell.").targets(&[target(instant_spell)]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::BANT_CHARM };

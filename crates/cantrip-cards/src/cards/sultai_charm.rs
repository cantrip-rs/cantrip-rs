use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target monocolored creature" (CR 115.1, 105.2a): a creature that is exactly one color; a colorless one is not monocolored
/// (the ruling).
fn monocolored_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).colors.is_monocolored())
}

/// "Choose one —" (CR 700.2): destroy target monocolored creature, or target artifact or enchantment (CR 701.8a), or draw two
/// cards and then discard one (CR 121.1, 701.9).
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target monocolored creature.").targets(&[target(monocolored_creature)]),
    mode(effects::destroy_first_target, "Destroy target artifact or enchantment.").targets(&[targets::ARTIFACT_OR_ENCHANTMENT]),
    mode(effects::draw_then_discard::<2, 1>, "Draw two cards, then discard a card."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SULTAI_CHARM };

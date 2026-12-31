use cantrip_api::*;
use cantrip_mechanics::{effects, same_name, targets, triggers};
use cantrip_oracle as oracle;

/// "Target card with the same name as that spell from your graveyard" (CR 115.1, 201.2): that spell is the trigger's subject, whose name
/// is read as it last was if it has left the stack (CR 608.2h).
fn card_in_your_graveyard_named_like_that_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::any_card_in_your_graveyard(q, asker, t)
        && matches!((t, q.event_subject()), (Target::Object(card), Target::Object(spell)) if same_name(q, spell, card))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_an_instant_or_sorcery_from_your_hand),
        |g, item| effects::may_cast_first_target(g, item, None, false, ExileInstead::Never),
        "Whenever you cast an instant or sorcery spell from your hand, you may cast target card with the same name as that spell from your graveyard.",
    )
    .targets(&[target(card_in_your_graveyard_named_like_that_spell)])],
    ..oracle::HARNESS_THE_STORM
};

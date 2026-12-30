use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "non-Faerie spell" (CR 115.1, 205.3): a spell on the stack without the subtype, read through this card's words (CR 612.2),
/// a kindred spell's subtype counting as any other.
fn non_faerie_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.state().stack.iter().any(|i| i.kind == StackKind::Spell && i.object == id)
        && !q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Faerie)))
}

/// "Counter target non-Faerie spell. If that spell is countered this way, exile it instead of putting it into its owner's
/// graveyard." (CR 701.6a)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(non_faerie_spell)], effects::counter_first_target_into_exile),
    ..oracle::FAERIE_TRICKERY
};

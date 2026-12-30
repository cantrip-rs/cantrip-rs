use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

const INSTANT_OR_SORCERY: u16 = TypeSet::of(&[CardType::Instant, CardType::Sorcery]).0;

fn your_instant_sorcery_and_dragon_spells(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_spells_of_types::<0>(q, source, affected, so_far)
        && (so_far.types.0 & INSTANT_OR_SORCERY != 0 || so_far.has_subtype(q.words(source).subtype(Subtype::Dragon)))
}

/// Read off the turn's record, so that a Taigam killed in response still attacked as the ability resolves (CR 608.2h).
fn attacked_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.history().attacked_this_turn(asker.source)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_instant_sorcery_and_dragon_spells,
        statics::cant_be_countered,
        "Instant, sorcery, and Dragon spells you control can't be countered.",
    )
    .everywhere()],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_an_instant_or_sorcery_from_your_hand),
        effects::the_cast_spell_gains_rebound,
        "Whenever you cast an instant or sorcery spell from your hand, if Taigam attacked this turn, that spell gains rebound.",
    )
    .condition(attacked_this_turn)],
    ..oracle::TAIGAM_OJUTAI_MASTER
};

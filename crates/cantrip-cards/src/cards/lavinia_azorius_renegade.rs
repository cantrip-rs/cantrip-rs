use cantrip_api::*;
use cantrip_mechanics::{effects, lands_you_control, spent};
use cantrip_oracle as oracle;

/// "Each opponent can't cast noncreature spells with mana value greater than the number of lands that player controls."
/// (CR 101.2, 601.3, 202.3): judged on the spell as it would be cast, its {X} as chosen (CR 202.3e), and against the lands of
/// the player casting it.
fn opponents_noncreature_spells_within_their_lands(q: &dyn Query, asker: &Asker, caster: PlayerId, spell: ObjectId) -> bool {
    caster == asker.controller || q.chars(spell).is(CardType::Creature) || q.mana_value(spell) as usize <= lands_you_control(q, caster)
}

pub static CARD: CardDef = CardDef {
    spell_rules: &[opponents_noncreature_spells_within_their_lands],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, spent::an_opponent_casts_a_spell_without_spending_mana),
        effects::counter_subject_spell,
        "Whenever an opponent casts a spell, if no mana was spent to cast it, counter that spell.",
    )],
    ..oracle::LAVINIA_AZORIUS_RENEGADE
};

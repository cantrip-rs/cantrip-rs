use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// Redirecting costs life, so neither answer is the default (`Question::yes_is_default`).
static REDIRECT: Question = Question::new("Redirect", "have that damage dealt to you instead?", "", "Redirect", "Decline").no_default();

/// Damage to any creature may be redirected to the spell's controller (CR 614.1a, 614.9).
fn applies(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if matches!(d.target, Target::Object(o) if q.chars(o).is(CardType::Creature)))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], replacements::make_replacement_this_turn),
    granted_replacements: &[granted_replacement(ReplacementKind::Damage, applies, replacements::damage_dealt_to_you_instead, "redirect damage to you")
        .optional(&REDIRECT)
        .text("Until end of turn, if damage would be dealt to any creature, you may have that damage dealt to you instead.")],
    ..oracle::BLOOD_OF_THE_MARTYR
};

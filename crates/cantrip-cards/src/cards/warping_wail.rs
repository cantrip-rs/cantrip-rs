use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Creature with power or toughness 1 or less" (CR 208.1): either is enough.
fn small_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).power.is_some_and(|p| p <= 1) || q.chars(id).toughness.is_some_and(|t| t <= 1))
}

/// "Sorcery spell": a spell on the stack with the card type sorcery (CR 112.1).
fn sorcery_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Sorcery))
}

/// "Choose one — • Exile target creature with power or toughness 1 or less. • Counter target sorcery spell. • Create a 1/1
/// colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}."" (CR 700.2)
static MODES: ModalDef = modes(&[
    mode(effects::exile_first_target, "Exile target creature with power or toughness 1 or less.").targets(&[target(small_creature)]),
    mode(effects::counter_first_target, "Counter target sorcery spell.").targets(&[target(sorcery_spell)]),
    mode(tokens::create_eldrazi_scions::<1>, "Create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\""),
])
.choose(1, 1);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODES),
    ..oracle::WARPING_WAIL
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];

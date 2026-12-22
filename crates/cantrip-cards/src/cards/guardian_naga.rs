use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "During your turn, prevent all damage that would be dealt to this creature." (CR 615.1, 611.2a): only damage dealt to the
/// creature itself, and only while its controller's turn is the active one.
fn during_your_turn_prevents_damage_to_this(q: &dyn Query, asker: &Asker, e: &DamageEvent) -> bool {
    matches!(e.target, Target::Object(o) if o == asker.source) && q.state().turn.active == asker.controller
}

/// The Adventure, Banishing Coils: "Exile target artifact or enchantment." (CR 701.13a)
pub static BANISHING_COILS_CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], effects::exile_first_target),
    ..oracle::BANISHING_COILS
};

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "During your turn, prevent all damage that would be dealt to this creature.",
        applies: during_your_turn_prevents_damage_to_this,
        amount: PreventionAmount::All,
        then: None,
    }],
    adventure: Some(&BANISHING_COILS_CARD),
    ..oracle::GUARDIAN_NAGA
};

pub static EXTRA: &[&CardDef] = &[&BANISHING_COILS_CARD];

use cantrip_api::*;
use cantrip_mechanics::{redirection, replacements, targets};
use cantrip_oracle as oracle;

/// "If a spell would deal damage" (CR 614.1a, 615.1a): any player's spell, on the stack or as it last was there (CR 608.2h), and not a
/// permanent it has become (the ruling).
fn by_a_spell(q: &dyn Query, d: &DamageEvent) -> bool {
    targets::spell_or_last_known(q, d.source).is_some()
}

/// "... to you or another permanent you control": damage to Rem Karolus himself is dealt.
fn spell_damage_to_you_or_another_permanent_you_control(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    by_a_spell(q, d) && d.target != Target::Object(asker.source) && redirection::to_you_or_a_permanent_you_control(q, asker, d)
}

fn spell_damage_to_an_opponent_or_their_permanent(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if by_a_spell(q, d)) && replacements::damage_to_an_opponent_or_their_permanent(q, asker, proposal)
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents a spell's damage to you or another permanent you control",
        applies: spell_damage_to_you_or_another_permanent_you_control,
        amount: PreventionAmount::All,
        then: None,
    }],
    replacements: &[replacement(
        ReplacementKind::Damage,
        spell_damage_to_an_opponent_or_their_permanent,
        replacements::plus::<1>,
        "deals that much damage plus 1 instead",
    )],
    ..oracle::REM_KAROLUS_STALWART_SLAYER
};

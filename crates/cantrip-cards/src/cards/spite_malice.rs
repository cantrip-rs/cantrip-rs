use cantrip_api::*;
use cantrip_mechanics::{destroy_target_no_regen, effects, targets};
use cantrip_oracle as oracle;

/// "Target nonblack creature" (CR 115.1): a creature on the battlefield that is not black. Malice prints it.
fn nonblack_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.chars(id).is(CardType::Creature) && !q.chars(id).colors.has(q.words(asker.source).color(Color::Black)))
}

/// "Destroy target nonblack creature. It can't be regenerated." (CR 608.2, 701.8a, 701.19c): the destruction ignores any
/// regeneration shield.
fn destroy_nonblack_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target_no_regen(g, item, 0);
    Ok(())
}

pub static SPITE: CardDef = CardDef {
    spell: spell(&[targets::NONCREATURE_SPELL], effects::counter_first_target),
    ..oracle::SPITE
};

pub static MALICE: CardDef = CardDef {
    spell: spell(&[target(nonblack_creature)], destroy_nonblack_creature),
    ..oracle::MALICE
};

pub static CARD: CardDef = CardDef {
    split: Some((&SPITE, &MALICE)),
    ..oracle::SPITE_MALICE
};

pub static EXTRA: &[&CardDef] = &[&SPITE, &MALICE];

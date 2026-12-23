use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays_reporting, targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature or battle spell" (CR 115.1, 205.2a): a spell on the stack with the card type creature or battle.
fn creature_or_battle_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Creature) || q.chars(id).is(CardType::Battle))
}

const TARGET: TargetSpec = target(creature_or_battle_spell);

/// "Counter target creature or battle spell unless its controller pays {4}. If they do, you incubate 2" (CR 118.12, 701.53a): the
/// incubate happens only when the spell's controller paid, and the Incubator is made for this spell's controller; a spell that was
/// countered, or whose target was no longer legal, gives none.
fn counter_unless_paid_then_incubate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some((_, true)) = counter_unless_pays_reporting(g, item, 0, mana("{4}"))? {
        tokens::incubate_n::<2>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[TARGET], counter_unless_paid_then_incubate),
    ..oracle::ASSIMILATE_ESSENCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];

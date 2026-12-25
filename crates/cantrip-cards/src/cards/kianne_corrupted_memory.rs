use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::YOU_DRAW_A_CARD;
use cantrip_oracle as oracle;

/// "As long as Kianne's power is even, you may cast noncreature spells as though they had flash" (CR 601.3b, 613.4): its
/// controller's noncreature spells, while Kianne's power (read now, CR 613) is even. Zero is even.
fn noncreature_while_power_even(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && !q.chars(spell).is(CardType::Creature) && q.chars(asker.source).power.is_some_and(|p| p % 2 == 0)
}

/// "As long as Kianne's power is odd, you may cast creature spells as though they had flash" (CR 601.3b, 613.4): its
/// controller's creature spells, while Kianne's power (read now, CR 613) is odd.
fn creature_while_power_odd(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && q.chars(spell).is(CardType::Creature) && q.chars(asker.source).power.is_some_and(|p| p % 2 != 0)
}

/// "Whenever you draw a card, put a +1/+1 counter on Kianne" (CR 121.2): once for each card drawn.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOU_DRAW_A_CARD, effects::plus_one_counter_on_this, "Whenever you draw a card, put a +1/+1 counter on Kianne.")],
    flash_rules: &[noncreature_while_power_even, creature_while_power_odd],
    ..oracle::KIANNE_CORRUPTED_MEMORY
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Spell that targets a creature" (CR 115.1a, 115.9b): at least one of its targets is, now, a creature on the battlefield.
fn spell_that_targets_a_creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::spell_with_a_target(q, t, |target| targets::is_a_creature(q, target))
}

/// "Counter target spell that targets a creature. Draw a card." (CR 701.6, 121.1, 608.2c): the card is drawn whether or not the spell can be countered.
fn counter_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(spell_that_targets_a_creature)], counter_and_draw),
    ..oracle::CONFOUND
};

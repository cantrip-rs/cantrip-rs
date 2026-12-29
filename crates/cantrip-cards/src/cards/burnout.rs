use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets};
use cantrip_oracle as oracle;

/// "Target instant spell" (CR 115.1a, 112.1).
fn instant_spell(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Instant))
}

/// "Counter target instant spell if it's blue. Draw a card at the beginning of the next turn's upkeep." (CR 701.6a, 603.7a): any instant
/// spell is a legal target, the color is asked as this resolves (the ruling), and the draw is set up whatever the color was. With
/// its one target gone the spell doesn't resolve, and no draw is set up (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    if g.chars(spell).colors.has(g.words(item.object).color(Color::Blue)) {
        g.counter(spell);
    }
    g.end_sentence();
    delayed::draw_at_next_turns_upkeep(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(instant_spell)], effect),
    delayed: &[delayed_trigger(effects::draw_a_card, "Draw a card at the beginning of the next turn's upkeep.")],
    ..oracle::BURNOUT
};

//! Sunburst (CR 702.44a), a static ability that functions as the object enters: "If this object is entering as a creature,
//! ignoring any type-changing effects that would affect it, it enters with a +1/+1 counter on it for each color of mana spent to
//! cast it. Otherwise, it enters with a charge counter on it for each color of mana spent to cast it." Colorless is not a color
//! (CR 105.1), and an object never cast spent none (CR 702.44b, 400.7). Engineered Explosives and Pentad Prism (charge
//! counters), and Arcbound Wanderer, Skyreach Manta and Suntouched Myr (+1/+1 counters) print it. The number also sets
//! another ability's (CR 702.44c): Arcbound Wanderer's "Modular-Sunburst".
//!
//! A card with sunburst has `enters: Some(sunburst::enters)`. A card that gives it (Lux Artillery) lists `GIVEN` in `delayed`.

use cantrip_api::*;

/// How many colors of mana were spent to cast `object` (CR 702.44a, and converge, CR 207.2c: Prismatic Ending, Together as One,
/// Archaic's Agony, Magmablood Archaic, Snarl Song and Wildgrowth Archaic print it). A `Query`, not a `Game`, so a replacement
/// effect that reads the count, which has only that (Wildgrowth Archaic's), can ask it too.
pub fn colors_spent(q: &dyn Query, object: ObjectId) -> i32 {
    let spent = q.obj(object).spent;
    [Mana::W, Mana::U, Mana::B, Mana::R, Mana::G].iter().filter(|&&m| spent.get(m) > 0).count() as i32
}

/// The counters it enters with, as the card prints the ability.
pub fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let colors = colors_spent(g, entering.object);
    entering.counters[kind(g, entering) as usize] += colors;
    Ok(())
}

/// +1/+1 counters if it is entering as a creature, type-changing effects ignored (CR 702.44a), charge counters otherwise: by the
/// card it enters as a copy of, else its own (CR 707.2, 707.5), so that Copy Artifact copying Suntouched Myr enters as a creature.
fn kind(q: &dyn Query, entering: &Entering) -> CounterKind {
    let card = entering.copy.map_or_else(|| q.obj(entering.object).card, |c| c.card);
    if q.token_chars(card, entering.copy).is(CardType::Creature) { CounterKind::PlusOne } else { CounterKind::Charge }
}

fn count(q: &dyn Query, entering: &Entering) -> u32 {
    colors_spent(q, entering.object) as u32
}

/// Sunburst as an ability an effect gives (CR 702.44a, 613.1f): each one given applies separately (CR 702.44d).
pub const GIVEN: AbilityDef = AbilityDef::EntersWith(EntersWithDef { counter: kind, count, text: "Sunburst" });

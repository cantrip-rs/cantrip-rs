use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, targets};
use cantrip_oracle as oracle;

/// "Target red creature or red planeswalker" (CR 115.1, 105.2): the color word is read in this spell's own text (CR 612).
fn red_creature_or_planeswalker(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_OR_PLANESWALKER.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).colors.has(q.words(asker.source).color(Color::Red)))
}

/// "Chandra's Defeat deals 5 damage to target red creature or red planeswalker. If that permanent is a Chandra planeswalker, you
/// may discard a card. If you do, draw a card." (CR 608.2c, 701.9): the permanent is judged after the damage, which moves nothing
/// by itself (state-based actions wait for the spell to finish, CR 704.3).
fn defeat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    damage_target(g, item, 0, 5);
    g.end_sentence();
    let chars = g.chars(permanent);
    if chars.is(CardType::Planeswalker) && chars.has_subtype(Subtype::Chandra) {
        effects::may_discard_to_draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(red_creature_or_planeswalker)], defeat),
    ..oracle::CHANDRAS_DEFEAT
};

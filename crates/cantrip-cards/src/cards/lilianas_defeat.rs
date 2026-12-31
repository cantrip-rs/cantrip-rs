use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target black creature or black planeswalker" (CR 105.2, 115.1), the color word read through the words of the spell (CR 612).
fn black_creature_or_planeswalker(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_OR_PLANESWALKER.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).colors.has(q.words(asker.source).color(Color::Black)))
}

/// "Destroy target black creature or black planeswalker. If that permanent was a Liliana planeswalker, her controller loses 3
/// life." (CR 701.8a, 608.2h): what it was and who controlled it are read as it was, before the destruction; the loss does
/// not ask whether it was destroyed, so an indestructible one still costs its controller.
fn lilianas_defeat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let chars = g.chars(permanent);
    let was_liliana = chars.is(CardType::Planeswalker) && chars.has_subtype(Subtype::Liliana);
    let controller = g.controller(permanent);
    g.destroy(permanent);
    g.end_sentence();
    if was_liliana {
        g.lose_life(controller, 3);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(black_creature_or_planeswalker)], lilianas_defeat), ..oracle::LILIANAS_DEFEAT };

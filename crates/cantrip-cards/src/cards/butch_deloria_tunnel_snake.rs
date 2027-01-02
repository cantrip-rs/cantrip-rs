use cantrip_api::*;
use cantrip_mechanics::{pump, targets, triggers};
use cantrip_oracle as oracle;

/// "It gets +1/+1 until end of turn for each other Rogue and/or Snake you control" (CR 608.2c, 611.2c): counted once, as the
/// ability resolves; a permanent that is both counts once.
fn rule(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let (rogue, snake) = (words.subtype(Subtype::Rogue), words.subtype(Subtype::Snake));
    let others = g.permanents_of(item.controller).into_iter().filter(|&id| {
        let chars = g.chars(id);
        id != item.object && (chars.has_subtype(rogue) || chars.has_subtype(snake))
    });
    let n = others.count() as i32;
    pump(g, item.object, item.object, n, n);
    Ok(())
}

/// "Put a menace counter on another target creature. It becomes a Rogue in addition to its other types." (CR 122.1b, 611.2a): for as
/// long as it stays on the battlefield, whatever becomes of the counter.
fn make_a_rogue(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::Menace, 1);
    g.end_sentence();
    let rogue = g.words(item.object).subtype(Subtype::Rogue);
    g.add_effect(item.object, creature, EffectKind::AddSubtype(rogue), Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            rule,
            "Tunnel Snakes Rule! \u{2014} Whenever Butch DeLoria attacks, it gets +1/+1 until end of turn for each other Rogue and/or Snake you control.",
        ),
        ability(
            cost("{1}{B}"),
            make_a_rogue,
            "{1}{B}: Put a menace counter on another target creature. It becomes a Rogue in addition to its other types.",
        )
        .targets(&[targets::OTHER_CREATURE]),
    ],
    ..oracle::BUTCH_DELORIA_TUNNEL_SNAKE
};

use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever The Ghoul or another nontoken Zombie or Mutant you control dies" (CR 700.4, 603.10a): The Ghoul whatever it is by then; the
/// types are words of this card's text (CR 612.2).
fn this_or_another_zombie_or_mutant_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let words = q.words(me.source);
    triggers::dying(q, me.source, triggers::Which::ThisOrAnother, event, |q, old| {
        let permanent = q.chars(old);
        q.controller(old) == me.controller
            && !q.obj(old).token
            && (permanent.has_subtype(words.subtype(Subtype::Zombie)) || permanent.has_subtype(words.subtype(Subtype::Mutant)))
    })
    .and(Fired::PLAIN)
}

/// "Target player gets two rad counters. If that player is you, create a Treasure token." (CR 122.1, 608.2c)
fn irradiate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.give_rad(player, 2);
    g.end_sentence();
    if player == item.controller {
        tokens::create_a_treasure(g, item)?;
    }
    Ok(())
}

/// First strike is a core keyword read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_another_zombie_or_mutant_dies),
        irradiate,
        "Whenever The Ghoul or another nontoken Zombie or Mutant you control dies, target player gets two rad counters. If that player is you, create a Treasure token.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::THE_GHOUL_GUNSLINGER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];

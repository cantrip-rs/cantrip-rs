use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a spell you've cast is countered, draw a card." (CR 701.6a, 603.2): the spell was cast by this enchantment's controller
/// (CR 601.2i, its `Cast` record in the game's history), whoever countered it. A spell an opponent cast and you countered does not
/// count, and each spell countered triggers it on its own (CR 603.2c).
fn a_spell_you_cast_is_countered(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Countered { spell } = event else { return None };
    if q.history().casts_by(me.controller).any(|cast| cast.spell == *spell) { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::COUNTERED, a_spell_you_cast_is_countered),
        |g, item| effects::draw(g, item, 1),
        "Whenever a spell you've cast is countered, draw a card.",
    )],
    ..oracle::MULTANIS_PRESENCE
};

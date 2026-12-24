use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever you cast a spell from your graveyard, draw a card." (CR 601.2a, 603.2.) The spell is one its controller casts from
/// their own graveyard (the zone it was cast from is the graveyard, and the card is the caster's own, CR 400.3); a spell cast from
/// a hand, or from another graveyard, does not trigger.
fn you_cast_a_spell_from_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && cantrip_mechanics::cast_from_your_graveyard(q, *spell, me.controller) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_spell_from_your_graveyard),
        |g, item| effects::draw(g, item, 1),
        "Whenever you cast a spell from your graveyard, draw a card.",
    )],
    ..oracle::SECRETS_OF_THE_DEAD
};

use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "When you cast your commander" (CR 903.8, 601.2i): a spell you cast whose card is your commander, one you own (CR 903.3), as it is
/// cast. A commander you own that another player cast does not count, and nor does your spell that is not a commander.
fn you_cast_your_commander(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.obj(*spell).commander && q.obj(*spell).owner == me.controller => {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_your_commander),
        effects::return_this_card_to_battlefield,
        "When you cast your commander, return this card from your graveyard to the battlefield.",
    )
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::SKYFIRE_PHOENIX
};

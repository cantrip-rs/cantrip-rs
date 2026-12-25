use cantrip_api::*;
use cantrip_mechanics::{library, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a spell from exile or a land you control enters from exile" (CR 601.2a, 305.1, 400.7): a spell its controller
/// cast from exile (`triggers::you_cast_a_spell_from_exile`), or a land its controller controls that entered the battlefield from
/// exile, whether played from there or put there by an effect. Only Faldorn prints the land half, so it is written here.
fn you_cast_a_spell_or_land_enters_from_exile(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, from, to, .. }
            if from.is(ZoneKind::Exile) && to.is(ZoneKind::Battlefield) && q.controller(*new) == me.controller && q.chars(*new).is(CardType::Land) =>
        {
            Fired::PLAIN
        }
        _ => triggers::you_cast_a_spell_from_exile(q, me, event),
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::ZONE_CHANGE.0), you_cast_a_spell_or_land_enters_from_exile),
            tokens::create_a_wolf,
            "Whenever you cast a spell from exile or a land you control enters from exile, create a 2/2 green Wolf creature token.",
        ),
        ability(
            cost("{1}").and(TAP).and(discard_cards(1)),
            library::exile_top_card_play_this_turn,
            "{1}, {T}, Discard a card: Exile the top card of your library. You may play it this turn.",
        ),
    ],
    ..oracle::FALDORN_DREAD_WOLF_HERALD
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];

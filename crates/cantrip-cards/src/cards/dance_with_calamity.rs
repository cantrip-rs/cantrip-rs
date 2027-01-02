use cantrip_api::*;
use cantrip_mechanics::{choose, effects, top_of_library};
use cantrip_oracle as oracle;

const EXILE_ANOTHER: Question =
    Question::new("ExileTopCard", "exile the top card of your library?", "With a total mana value of 13 or less you may cast them free", "Exile it", "Stop");

/// "Shuffle your library. As many times as you choose, you may exile the top card of your library." (CR 701.24a, 608.2d): each card is
/// seen before the next choice (the ruling). "If the total mana value of the cards exiled this way is 13 or less, you may cast any number
/// of spells from among those cards without paying their mana costs" (CR 608.2g, 118.9): what isn't cast stays exiled.
fn dance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.shuffle(you);
    g.end_sentence();
    let mut exiled: Vec<ObjectId> = Vec::new();
    loop {
        let top = top_of_library(g, you, 1);
        if top.is_empty() || !effects::ask_may(g, you, item.object, Purpose::Ask(&EXILE_ANOTHER))? {
            break;
        }
        exiled.extend(g.exile_all(&top).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)));
        g.end_sentence();
    }
    if exiled.iter().map(|&card| g.mana_value(card)).sum::<u32>() > 13 {
        return Ok(());
    }
    choose::cast_any_number_free(g, you, item.object, &exiled)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], dance), ..oracle::DANCE_WITH_CALAMITY };

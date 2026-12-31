use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets};
use cantrip_oracle as oracle;

/// "Target opponent mills a card, then repeats this process until a creature card or X cards have been put into their graveyard this
/// way, whichever comes first. If one or more creature cards were put into that graveyard this way, sacrifice this artifact and put
/// one of them onto the battlefield under your control." (CR 701.17a, 608.2c, 701.21a). A card a replacement effect sends elsewhere
/// is not put into the graveyard, so with Leyline of the Void the whole library goes (the ruling); the card is put onto the
/// battlefield though the artifact can't be sacrificed (the ruling). With nothing but cards that go back into the library it repeats
/// for ever, and the game is a draw (CR 104.4b, `Game::reached_event_limit`).
fn obey(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let mut put = 0;
    let mut creatures = Vec::new();
    while creatures.is_empty() && put < item.x && !g.reached_event_limit() {
        let milled = g.mill_result(opponent, 1).milled;
        if milled.is_empty() {
            break;
        }
        for card in milled {
            if g.obj(card).zone == Zone::graveyard(opponent) {
                put += 1;
                if g.chars(card).is(CardType::Creature) {
                    creatures.push(card);
                }
            }
        }
    }
    if creatures.is_empty() {
        return Ok(());
    }
    g.sacrifice(you, &[item.object]);
    g.end_sentence();
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, creatures, select::cards(select::exactly(1)))?;
    for card in chosen {
        g.put_onto_battlefield_by(card, you, false, you)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}").and(TAP),
        obey,
        "{X}, {T}: Target opponent mills a card, then repeats this process until a creature card or X cards have been put into their graveyard this way, whichever comes first. If one or more creature cards were put into that graveyard this way, sacrifice this artifact and put one of them onto the battlefield under your control. X can't be 0.",
    )
    .targets(&[targets::OPPONENT])
    .x_cant_be_zero()],
    ..oracle::HELM_OF_OBEDIENCE
};

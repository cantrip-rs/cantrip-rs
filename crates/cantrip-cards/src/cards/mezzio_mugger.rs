use cantrip_api::*;
use cantrip_mechanics::{blitz, library, triggers};
use cantrip_oracle as oracle;

/// "Exile the top card of each player's library. You may play those cards this turn, and you may spend mana as though it were
/// mana of any color to cast those spells." (CR 406.3, 305.1, 609.4b): the cards leave together, face up, and each that arrived
/// in exile may be played by this ability's controller at its usual time, for its usual costs, until the turn ends.
fn exile_the_tops_and_play_them_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tops = library::top_card_of_each_library(g);
    let exiled = g.exile_all(&tops);
    g.end_sentence();
    for card in exiled {
        if g.obj(card).zone.is(ZoneKind::Exile) {
            g.allow_play(card, item.controller, PlayGrant { lands: true, any_color: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            exile_the_tops_and_play_them_this_turn,
            "Whenever this creature attacks, exile the top card of each player's library. You may play those cards this turn, and you may spend mana as though it were mana of any color to cast those spells.",
        ),
    ],
    ways: &[blitz::way(mana("{2}{R}"), "Blitz {2}{R}")],
    end_step_riders: blitz::RIDERS,
    delayed: blitz::DELAYED,
    statics: &[blitz::HASTE_AND_DRAW],
    ..oracle::MEZZIO_MUGGER
};

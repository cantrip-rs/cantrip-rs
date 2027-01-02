use cantrip_api::*;
use cantrip_mechanics::{choose, library, select};
use cantrip_oracle as oracle;

/// "I \u{2014} Each player mills four cards. Then you may exile a creature or planeswalker card from each graveyard." (CR 701.17a,
/// 608.2c, 607.2a): the controller chooses up to one from each graveyard, in turn order, and they are exiled together, with this
/// Saga.
fn mill_then_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    library::each_player_mills(g, 4);
    g.end_sentence();
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut chosen = Vec::new();
    for player in players {
        let cards: Vec<ObjectId> = g
            .state()
            .graveyard_cards(player)
            .filter(|&card| g.chars(card).is(CardType::Creature) || g.chars(card).is(CardType::Planeswalker))
            .collect();
        chosen.extend(choose::select(g, you, item.object, Purpose::Exile, cards, select::cards(select::up_to(1)))?);
    }
    g.exile_with(&chosen, g.linked(item), false);
    Ok(())
}

/// "II, III \u{2014} Until end of turn, you may cast spells from among cards exiled with this Saga, and you may spend mana as though it
/// were mana of any color to cast those spells." (CR 601.3, 607.2a, 609.4b, 611.2c): spells only, each at its own timing, a card
/// exiled with the Saga later this turn among them.
fn may_cast_the_exiled_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let grant = PlayGrant { any_color: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    g.allow_play_exiled_with(g.linked(item), item.controller, grant, false);
    Ok(())
}

const LATER: &str = "II, III \u{2014} Until end of turn, you may cast spells from among cards exiled with this Saga, and you may spend mana as though it were mana of any color to cast those spells.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, mill_then_exile, "I \u{2014} Each player mills four cards. Then you may exile a creature or planeswalker card from each graveyard."),
        chapter(2, may_cast_the_exiled_cards, LATER),
        chapter(3, may_cast_the_exiled_cards, LATER),
    ],
    ..oracle::KING_NARFIS_BETRAYAL
};

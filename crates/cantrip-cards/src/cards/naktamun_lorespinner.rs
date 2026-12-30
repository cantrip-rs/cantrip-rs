use cantrip_api::*;
use cantrip_mechanics::{effects, hand, prepare, triggers};
use cantrip_oracle as oracle;

/// Naktamun Lorespinner's prepare spell (CR 723): not a card, only ever a copy. "Each player discards their hand, then draws
/// seven cards."
pub static WHEEL: CardDef = CardDef {
    name: "Wheel of Fortune",
    cost: mana("{2}{R}"),
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: spell(&[], effects::each_player_discards_hand_then_draws_seven),
    text: "Each player discards their hand, then draws seven cards.",
    ..CardDef::BLANK
};

/// "If a player has one or fewer cards in hand": any player in the game, asked as it would trigger and again as it resolves
/// (CR 603.4).
fn a_player_has_one_or_fewer_cards(q: &dyn Query, _: &Asker) -> bool {
    q.state().apnap().any(|player| hand::has_one_or_fewer_cards(q, player))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        prepare::become_prepared,
        "At the beginning of your upkeep, if a player has one or fewer cards in hand, this creature becomes prepared.",
    )
    .condition(a_player_has_one_or_fewer_cards)],
    prepare: Some(&WHEEL),
    ..oracle::NAKTAMUN_LORESPINNER
};

pub static EXTRA: &[&CardDef] = &[&WHEEL];

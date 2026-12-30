use cantrip_api::*;
use cantrip_mechanics::{effects, prepare, triggers};
use cantrip_oracle as oracle;

/// "Draw two cards. Each player loses 2 life." (CR 121.1, 119.3): two sentences, the draws done before the life is lost.
fn draw_two_then_each_player_loses_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 2);
    g.end_sentence();
    effects::each_player_loses_life::<2>(g, item)
}

/// Defacing Duskmage's prepare spell (CR 723): not a card, only ever a copy.
pub static VANDALS_EDIT: CardDef = CardDef {
    name: "Vandal's Edit",
    cost: mana("{1}{W}{B}"),
    types: TypeSet::of(&[CardType::Instant]),
    spell: spell(&[], draw_two_then_each_player_loses_two),
    text: "Draw two cards. Each player loses 2 life.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::AN_OPPONENT_DRAWS_THEIR_SECOND_CARD,
        prepare::become_prepared,
        "Whenever an opponent draws their second card each turn, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)",
    )],
    prepare: Some(&VANDALS_EDIT),
    ..oracle::DEFACING_DUSKMAGE
};

pub static EXTRA: &[&CardDef] = &[&VANDALS_EDIT];

use cantrip_api::*;
use cantrip_mechanics::{copy, effects, graveyards, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "CopyAsEnters",
    "enter as a copy of a creature card in a graveyard?",
    "If you don't, it enters as itself",
    "Choose a card",
    "Enter as itself",
);

/// "Each player mills three cards, then each opponent discards a card and you draw a card." (CR 701.17a, 701.9a, 608.2c): the
/// opponents choose with the milled cards in view, and discard before the draw.
fn mill_discard_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_player_mills::<3>(g, item)?;
    effects::each_opponent_discards_a_card(g, item)?;
    effects::draw(g, item, 1)
}

/// "You may have this creature enter as a copy of any creature card in a graveyard, except it's a 4/4 black Zombie in addition to
/// its other colors and types." (CR 614.1c, 707.9b): the exceptions are part of its copiable values, and the stated power and
/// toughness mean a defining ability of the copied card is not copied (CR 707.9d). Nothing is asked with no creature card there.
fn copy_of_a_creature_card(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let entering = entry.object;
    let cards: Vec<ObjectId> = graveyards::creature_cards_in_graveyards(g).collect();
    let exception = |q: &dyn Query, copy: Copiable| {
        let words = q.words(entering);
        copy.sized(4, 4).with_subtype(words.subtype(Subtype::Zombie)).with_color(words.color(Color::Black))
    };
    copy::enter_as_copy_of_one_of(g, entry, &cards, exception, &ASK)
}

pub static BACK: CardDef = CardDef { enters_as_copy: Some(copy_of_a_creature_card), ..oracle::LAZOTEP_CONVERT };

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        mill_discard_draw,
        "When this Siege enters, each player mills three cards, then each opponent discards a card and you draw a card.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_AMONKHET
};

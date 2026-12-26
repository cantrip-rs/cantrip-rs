use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{choose, effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 2/2 blue Spirit creature token with vigilance and ..." (CR 111.1)
fn a_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SPIRIT, 1)?;
    Ok(())
}

const A_PERMANENT: Selection = Selection::of(select::as_many_as_can(1), &[]).called("permanent");

/// "Target opponent chooses a permanent they control and returns it to its owner's hand. Then they shuffle each nonland permanent they
/// control into its owner's library." (CR 608.2c, 608.2d, 400.3): the choice is that player's and targets nothing; the rest is what they
/// control once it has returned.
fn unwind(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let permanents = g.permanents_of(opponent);
    let kept = choose::select(g, opponent, item.object, Purpose::ReturnToHand, permanents, A_PERMANENT)?;
    g.return_to_hand(&kept);
    let rest: Vec<ObjectId> = g.permanents_of(opponent).into_iter().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    g.put_into_library(&rest, LibraryPlace::ShuffledIn);
    Ok(())
}

pub static SPIRIT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Vigilance]),
    abilities: &[triggered(triggers::YOU_DRAW_A_CARD, effects::plus_one_counter_on_this, "Whenever you draw a card, put a +1/+1 counter on this token.")],
    text: "Vigilance\nWhenever you draw a card, put a +1/+1 counter on this token.",
    ..token!(Spirit)
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_DRAW_A_CARD, effects::put_loyalty_counter_on_this, "Whenever you draw a card, put a loyalty counter on Teferi."),
        ability(loyalty(0), effects::draw_a_card, "0: Draw a card."),
        ability(
            loyalty(-2),
            a_spirit,
            "\u{2212}2: Create a 2/2 blue Spirit creature token with vigilance and \"Whenever you draw a card, put a +1/+1 counter on this token.\"",
        ),
        ability(
            loyalty(-12),
            unwind,
            "\u{2212}12: Target opponent chooses a permanent they control and returns it to its owner's hand. Then they shuffle each nonland permanent they control into its owner's library.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::TEFERI_TEMPORAL_PILGRIM
};

pub static EXTRA: &[&CardDef] = &[&SPIRIT];

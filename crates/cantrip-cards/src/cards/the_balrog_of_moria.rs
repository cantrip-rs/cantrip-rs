use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ExileTheBalrogOfMoria",
    "exile The Balrog of Moria to exile up to one creature of each opponent?",
    "Exile up to one creature of each opponent",
    "Exile it",
    "Don't",
);

/// "for each opponent, exile up to one target creature that player controls" (CR 115.1, 601.2c, 603.12): the reflexive trigger
/// takes one slot per opponent. The targets still legal are exiled together (CR 608.2b, 701.13a).
const FOR_EACH_OPPONENT: TargetSpec = targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT.labelled("Creature {player} controls to exile");

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_DIES,
            |g, item| effects::may_exile_it_when_you_do(g, item, &CARD, &ASK),
            "When The Balrog of Moria dies, you may exile it. When you do, for each opponent, exile up to one target creature that player controls.",
        ),
        triggers::cycling(mana("{3}{R}"), "Cycling {3}{R} ({3}{R}, Discard this card: Draw a card.)"),
        triggered(triggers::YOU_CYCLE_THIS_CARD, tokens::create_two_treasures, "When you cycle this card, create two Treasure tokens."),
    ],
    delayed: &[delayed_trigger(
        effects::exile_targets,
        "When you do, for each opponent, exile up to one target creature that player controls.",
    )
    .targets(&[FOR_EACH_OPPONENT])],
    ..oracle::THE_BALROG_OF_MORIA
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];

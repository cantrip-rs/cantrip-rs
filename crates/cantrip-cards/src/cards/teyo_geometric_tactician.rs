use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

const DIRECTION: &str = "Until your next turn, each player may attack only the nearest opponent in the last chosen direction and planeswalkers controlled by that opponent.";

/// The 0/4 white Wall creature token with defender and flying (CR 111.4).
pub static WALL: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Defender, Keyword::Flying]),
    text: "Defender, flying",
    ..token!(Wall)
};

fn create_a_wall(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &WALL, 1)?;
    Ok(())
}

/// The −2 (CR 508.1c, 611.2c): the direction is chosen as this resolves (0 left, 1 right, the order of `lasting_rules` too), and binds
/// every creature declared as an attacker until your next turn, whatever becomes of Teyo. "The last chosen direction": a later −2 of
/// the same Teyo in that time takes the place of this one.
fn choose_left_or_right(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = choose::option(g, item.controller, item.object, item.ability.card, 0..2)?;
    g.add_lasting_rule(item, chosen, Target::None, Duration::UntilNextTurnOf(item.controller));
    Ok(())
}

/// "Each player": every creature, whoever controls it, is held to its controller's own nearest opponent.
fn every_creature(_: &dyn Query, _: &Asker, _: Target, _: ObjectId) -> bool {
    true
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, create_a_wall, "When Teyo enters, create a 0/4 white Wall creature token with defender and flying."),
        ability(loyalty(1), effects::you_and_first_target_player_each_draw::<1>, "+1: You and target opponent each draw a card.").targets(&[targets::OPPONENT]),
        ability(
            loyalty(-2),
            choose_left_or_right,
            "\u{2212}2: Choose left or right. Until your next turn, each player may attack only the nearest opponent in the last chosen direction and planeswalkers controlled by that opponent.",
        ),
    ],
    lasting_rules: &[
        LastingRule { text: DIRECTION, rule: LastingRuleKind::AttackOnlyNearestOpponent { left: true }, applies: every_creature },
        LastingRule { text: DIRECTION, rule: LastingRuleKind::AttackOnlyNearestOpponent { left: false }, applies: every_creature },
    ],
    labels: &["left", "right"],
    ..oracle::TEYO_GEOMETRIC_TACTICIAN
};

pub static EXTRA: &[&CardDef] = &[&WALL];

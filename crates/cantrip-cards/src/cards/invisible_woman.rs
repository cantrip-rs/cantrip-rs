use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "PayToPump",
    "pay {cost} so target creature gets +1/+0 for each creature you control and can't be blocked this turn?",
    "",
    "Pay {cost}",
    "Don't pay",
);

/// The 0/3 colorless Wall creature token with defender and reach that this card makes (CR 111.4). Only this card makes it, so it is
/// defined here rather than in `tokens`.
static WALL_0_3_DEFENDER_REACH: CardDef = CardDef {
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Defender, Keyword::Reach]),
    text: "Defender, reach",
    ..token!(Wall)
};

/// "If you've cast a noncreature spell this turn" (CR 603.4): a noncreature spell this player cast at any point this turn, of any
/// kind. Checked as the beginning-of-combat trigger goes on the stack and again as it resolves.
fn you_have_cast_a_noncreature_spell_this_turn(q: &dyn Query, me: &Asker) -> bool {
    q.history().casts_by(me.controller).any(|cast| !cast.is(CardType::Creature))
}

/// "Create a 0/3 colorless Wall creature token with defender and reach": the token is made as the trigger resolves, with no choice.
fn create_a_wall(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &WALL_0_3_DEFENDER_REACH, 1)?;
    Ok(())
}

/// "Target creature gets +1/+0 until end of turn for each creature you control and can't be blocked this turn" (CR 611.2a, 509.1b,
/// 608.2h): the creatures are counted once as it resolves, and nothing happens if the target is no longer a legal target (CR 608.2b).
fn target_creature_gets_plus_one_for_each_creature_you_control_and_cant_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = cantrip_mechanics::creatures_you_control(g, item.controller) as i32;
    g.one_instruction(&mut |g| {
        cantrip_mechanics::pump(g, item.object, creature, x, 0);
        effects::target_creature_cant_be_blocked_this_turn(g, item)
    })
}

pub static CARD: CardDef = CardDef {
    // "At the beginning of combat on your turn, if you've cast a noncreature spell this turn" is an intervening "if" (CR 603.4).
    // "Whenever you attack, you may pay {R}{G}{W}{U}. When you do, ..." pays as the attack trigger resolves and chooses the reflexive
    // trigger's target only once paid (CR 118.12, 603.12), the same shape as Labyrinth Adversary's {1}{R}.
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            create_a_wall,
            "At the beginning of combat on your turn, if you've cast a noncreature spell this turn, create a 0/3 colorless Wall creature token with defender and reach.",
        )
        .condition(you_have_cast_a_noncreature_spell_this_turn),
        triggered(
            triggers::YOU_ATTACK,
            |g, item| effects::may_pay_then_when_you_do(g, item, &CARD, cost("{R}{G}{W}{U}"), &PAY),
            "Whenever you attack, you may pay {R}{G}{W}{U}. When you do, target creature gets +1/+0 until end of turn for each creature you control and can't be blocked this turn.",
        ),
    ],
    delayed: &[delayed_trigger(
        target_creature_gets_plus_one_for_each_creature_you_control_and_cant_be_blocked,
        "When you do, target creature gets +1/+0 until end of turn for each creature you control and can't be blocked this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::INVISIBLE_WOMAN
};

pub static EXTRA: &[&CardDef] = &[&WALL_0_3_DEFENDER_REACH];

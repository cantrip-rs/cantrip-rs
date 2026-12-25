use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::tokens::{self, GOBLIN_SOLDIER_1_1_RED_WHITE};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

const PAY_X: Question = Question::new(
    "CreateGoblinSoldiers",
    "pay {X}?",
    "If you do, create X 1/1 red and white Goblin Soldier creature tokens",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

/// "When this enchantment enters, you may pay {X}. If you do, create X 1/1 red and white Goblin Soldier creature tokens" (CR
/// 107.3f, 111.1, 603.6a). X is chosen and paid as the ability resolves, 0 included; declining creates nothing. "If you do" is
/// not a reflexive trigger, so the tokens are made in this same resolution.
fn create_goblin_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(x) = g.may_pay_x(g.item_asker(item, you), item.object, cost("{X}"), PayX::ANY, &PAY_X)? else { return Ok(()) };
    tokens::create(g, you, &GOBLIN_SOLDIER_1_1_RED_WHITE, x)?;
    Ok(())
}

/// "{R/W}: Red creatures and white creatures you control gain first strike until end of turn." (CR 611.2c): the creatures
/// are those their controller has, and each is red or white, as this ability resolves; the grant then lasts to end of turn
/// whatever happens to their colors after.
fn red_and_white_creatures_gain_first_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_where_gain(g, item, &[Keyword::FirstStrike], |g, id| {
        let (words, colors) = (g.words(item.object), g.chars(id).colors);
        colors.has(words.color(Color::Red)) || colors.has(words.color(Color::White))
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            create_goblin_soldiers,
            "When this enchantment enters, you may pay {X}. If you do, create X 1/1 red and white Goblin Soldier creature tokens.",
        ),
        ability(
            cost("{R/W}"),
            red_and_white_creatures_gain_first_strike,
            "{R/W}: Red creatures and white creatures you control gain first strike until end of turn.",
        ),
    ],
    ..oracle::RISE_OF_THE_HOBGOBLINS
};

pub static EXTRA: &[&CardDef] = &[&GOBLIN_SOLDIER_1_1_RED_WHITE];

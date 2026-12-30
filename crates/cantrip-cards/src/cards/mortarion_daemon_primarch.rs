use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 2/2 black Astartes Warrior creature token with menace.
static ASTARTES_WARRIOR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Menace]),
    text: "Menace",
    ..token!(Astartes Warrior)
};

const PAY_X: Question =
    Question::new("CreateTokens", "pay {X}?", "If you do, create X 2/2 black Astartes Warrior creature tokens with menace", "Pay {cost}", "Don't pay").no_default();

/// "You may pay {X}. If you do, create X 2/2 black Astartes Warrior creature tokens with menace. X can't be greater than the amount of
/// life you lost this turn." (CR 107.3f, 118.12, 119.3): the life lost so far as the ability resolves, whatever was gained.
fn pay_x_for_astartes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let most = PayX::up_to(g.history().life_lost(you));
    if let Some(x) = g.may_pay_x(g.item_asker(item, you), item.object, cost("{X}"), most, &PAY_X)? {
        tokens::create(g, you, &ASTARTES_WARRIOR, x)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        pay_x_for_astartes,
        "Primarch of the Death Guard \u{2014} At the beginning of your end step, you may pay {X}. If you do, create X 2/2 black Astartes Warrior creature tokens with menace. X can't be greater than the amount of life you lost this turn.",
    )],
    ..oracle::MORTARION_DAEMON_PRIMARCH
};

pub static EXTRA: &[&CardDef] = &[&ASTARTES_WARRIOR];

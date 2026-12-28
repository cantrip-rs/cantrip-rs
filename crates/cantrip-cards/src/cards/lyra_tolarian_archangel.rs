use cantrip_api::*;
use cantrip_mechanics::{delayed, tokens, triggers};
use cantrip_oracle as oracle;

/// The 3/3 blue Angel creature token with flying.
pub static ANGEL: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Angel)
};

fn make_angel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ANGEL, 1)?;
    Ok(())
}

/// "If you've drawn three or more cards this turn" (CR 603.4), read from this turn's history.
fn drew_three_or_more(q: &dyn Query, asker: &Asker) -> bool {
    q.history().drawn(asker.controller) >= 3
}

fn draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EACH_END_STEP,
            make_angel,
            "At the beginning of each end step, if you've drawn three or more cards this turn, create a 3/3 blue Angel creature token with flying.",
        )
        .condition(drew_three_or_more),
        ability(
            cost("{3}{U}{U}"),
            delayed::this_turn_0,
            "{3}{U}{U}: Until end of turn, whenever Lyra deals combat damage to a player, draw two cards.",
        ),
    ],
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        draw_two,
        "Whenever Lyra deals combat damage to a player, draw two cards.",
    )],
    ..oracle::LYRA_TOLARIAN_ARCHANGEL
};

pub static EXTRA: &[&CardDef] = &[&ANGEL];

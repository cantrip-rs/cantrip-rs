use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

pub static ASSASSIN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Deathtouch, Keyword::Haste]),
    text: "Deathtouch, haste",
    ..token!(Assassin)
};

/// "If an opponent is the monarch" (CR 603.4, 726.1): not while there is no monarch.
fn an_opponent_is_the_monarch(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents(asker.controller).any(|p| q.state().player(p).monarch)
}

fn create_an_assassin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ASSASSIN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::become_monarch, "When Queen Marchesa enters, you become the monarch."),
        triggered(
            triggers::YOUR_UPKEEP,
            create_an_assassin,
            "At the beginning of your upkeep, if an opponent is the monarch, create a 1/1 black Assassin creature token with deathtouch and haste.",
        )
        .condition(an_opponent_is_the_monarch),
    ],
    ..oracle::QUEEN_MARCHESA
};

pub static EXTRA: &[&CardDef] = &[&ASSASSIN];

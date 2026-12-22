use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

pub static GOBLIN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Haste]),
    text: "Haste",
    ..token!(Goblin)
};

/// "Create a 2/1 red Goblin creature token with haste. Then if you're the monarch, for each creature token you control, create a
/// token that's a copy of it." (CR 608.2c, 707.2): the tokens are counted once the Goblin is there, and the copies enter together,
/// so no copy is copied.
fn create_a_goblin_then_copy_each_creature_token_if_monarch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    tokens::create(g, you, &GOBLIN, 1)?;
    if !g.state().player(you).monarch {
        return Ok(());
    }
    let copies: Vec<(Copiable, PlayerId)> = g
        .permanents_of(you)
        .into_iter()
        .filter(|&id| g.obj(id).token && g.chars(id).is(CardType::Creature))
        .map(|id| (g.copiable_values(id), you))
        .collect();
    g.create_token_copies_together(&copies)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::become_monarch, "When Chief Magistrate of Mercadia enters, you become the monarch."),
        triggered(
            triggers::YOUR_UPKEEP,
            create_a_goblin_then_copy_each_creature_token_if_monarch,
            "At the beginning of your upkeep, create a 2/1 red Goblin creature token with haste. Then if you're the monarch, for each creature token you control, create a token that's a copy of it.",
        ),
    ],
    ..oracle::CHIEF_MAGISTRATE_OF_MERCADIA
};

pub static EXTRA: &[&CardDef] = &[&GOBLIN];

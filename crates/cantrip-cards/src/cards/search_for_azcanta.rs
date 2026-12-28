use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

const TRANSFORM: Question = Question::new("TransformSearchForAzcanta", "transform Search for Azcanta?", "It becomes Azcanta, the Sunken Ruin", "Transform", "Don't transform");

/// "Surveil 1. Then if you have seven or more cards in your graveyard, you may transform Search for Azcanta." (CR 701.25a, 608.2c):
/// counted after the surveil, whether or not the card was put there. It transforms only if it hasn't since the
/// ability went on the stack (CR 701.27g).
fn surveil_then_may_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::surveil(g, item, 1)?;
    if g.graveyard_of(item.controller).len() >= 7 && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&TRANSFORM))? {
        g.transform_by(item.object, item)?;
    }
    Ok(())
}

/// "You may reveal a noncreature, nonland card from among them and put it into your hand." (CR 701.20, 401.4).
fn look(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let noncreature_nonland = |c: &Chars| !c.is(CardType::Creature) && !c.is(CardType::Land);
    library::look_at_top(g, item.controller, item.object, 4, (0, 1), true, noncreature_nonland, library::Rest::BottomChosen)?;
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
        ability(
            cost("{2}{U}, {T}"),
            look,
            "{2}{U}, {T}: Look at the top four cards of your library. You may reveal a noncreature, nonland card from among them and put it into your hand. Put the rest on the bottom of your library in any order.",
        ),
    ],
    ..oracle::AZCANTA_THE_SUNKEN_RUIN
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        surveil_then_may_transform,
        "At the beginning of your upkeep, surveil 1. Then if you have seven or more cards in your graveyard, you may transform Search for Azcanta.",
    )],
    back: Some(&BACK),
    ..oracle::SEARCH_FOR_AZCANTA
};

use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 red Pirate creature token with "This token can't block" and "Creatures you control attack each combat if able." Its "you" is
/// whoever controls the token (CR 109.5): the opponent of Pursued Whale's controller who created it.
pub static PIRATE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::CantBlock]),
    statics: &[static_ability(Layer::Ability, statics::your_creatures, statics::attacks_each_combat_if_able, "Creatures you control attack each combat if able.")],
    text: "This token can't block.\nCreatures you control attack each combat if able.",
    ..token!(Pirate)
};

/// "Each opponent creates a 1/1 red Pirate creature token" (CR 111.2, 101.4): all of them together.
fn each_opponent_creates_a_pirate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::each_opponent_creates(g, item, &PIRATE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        each_opponent_creates_a_pirate,
        "When this creature enters, each opponent creates a 1/1 red Pirate creature token with \"This token can't block\" and \"Creatures you control attack each combat if able.\"",
    )],
    // "Spells your opponents cast that target this creature cost {3} more to cast." (CR 601.2f)
    cost_changes: &[cost_reduction::spells_your_opponents_cast_that_target_this_cost_more::<3>],
    ..oracle::PURSUED_WHALE
};

pub static EXTRA: &[&CardDef] = &[&PIRATE];

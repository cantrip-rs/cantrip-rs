use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 red Goblin creature token with "Creatures you control attack each combat if able." Its "you" is whoever controls the token
/// (CR 109.5): the player Goblin Spymaster had create it.
pub static GOBLIN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    statics: &[static_ability(Layer::Ability, statics::your_creatures, statics::attacks_each_combat_if_able, "Creatures you control attack each combat if able.")],
    text: "Creatures you control attack each combat if able.",
    ..token!(Goblin)
};

/// "That player creates a 1/1 red Goblin creature token" (CR 111.2): the opponent whose end step it is, the trigger's subject.
fn that_player_creates_a_goblin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    tokens::create(g, player, &GOBLIN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_OPPONENTS_END_STEP,
        that_player_creates_a_goblin,
        "At the beginning of each opponent's end step, that player creates a 1/1 red Goblin creature token with \"Creatures you control attack each combat if able.\"",
    )],
    ..oracle::GOBLIN_SPYMASTER
};

pub static EXTRA: &[&CardDef] = &[&GOBLIN];

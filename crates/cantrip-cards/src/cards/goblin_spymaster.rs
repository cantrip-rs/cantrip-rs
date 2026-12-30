use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Creatures you control attack each combat if able" (CR 508.1d): a rule of the token's about its controller's creatures and no ability
/// they have (CR 613.11), so one that has lost all its abilities must attack too. "You" is whoever controls the token (CR 109.5):
/// the player Goblin Spymaster had create it.
fn creatures_you_control_attack_if_able(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    q.controller(creature) == asker.controller
}

/// The 1/1 red Goblin creature token with "Creatures you control attack each combat if able."
pub static GOBLIN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    attack_requirements: &[creatures_you_control_attack_if_able],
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

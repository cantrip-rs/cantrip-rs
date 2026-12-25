use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{champion, lands, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "CreateGoblinRogue",
    "create a 1/1 black Goblin Rogue creature token?",
    "A 1/1 black Goblin Rogue creature token",
    "Create a Goblin Rogue",
    "Don't",
);

/// "you may create a 1/1 black Goblin Rogue creature token" (CR 603.5, 608.2d, 111.1): its controller chooses as it resolves.
fn may_create_a_goblin_rogue(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        tokens::create(g, item.controller, &GOBLIN_ROGUE, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        champion::A_GOBLIN,
        champion::WHEN_THIS_LEAVES,
        triggered(
            when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Goblin) }>),
            may_create_a_goblin_rogue,
            "Whenever a Goblin you control deals combat damage to a player, you may create a 1/1 black Goblin Rogue creature token.",
        ),
    ],
    ..oracle::BOGGART_MOB
};

/// The 1/1 black Goblin Rogue creature token (CR 111.1, 111.4). Boggart Mob makes it.
pub static GOBLIN_ROGUE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Goblin Rogue)
};

pub static EXTRA: &[&CardDef] = &[&GOBLIN_ROGUE];

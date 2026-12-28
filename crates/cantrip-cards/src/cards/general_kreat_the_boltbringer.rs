use cantrip_api::*;
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::triggers::{you_attack_with_a_creature_of_subtype, ANOTHER_CREATURE_YOU_CONTROL_ENTERS};
use cantrip_mechanics::{effects, lands, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 red Goblin creature token that's tapped and attacking" (CR 508.4): its controller chooses what it attacks,
/// which need not be what the Goblins that attacked are attacking (the ruling). It was never declared as an attacker.
fn goblin_tapped_and_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let goblin = g.card_id(&tokens::GOBLIN);
    create_attacking_of_your_choice(g, item.controller, item.object, goblin, 1, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Goblin) }>),
            goblin_tapped_and_attacking,
            "Whenever one or more Goblins you control attack, create a 1/1 red Goblin creature token that's tapped and attacking.",
        )
        .once_per_batch(),
        triggered(ANOTHER_CREATURE_YOU_CONTROL_ENTERS, effects::damage_each_opponent_n::<1>, "Whenever another creature you control enters, General Kreat deals 1 damage to each opponent."),
    ],
    ..oracle::GENERAL_KREAT_THE_BOLTBRINGER
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];

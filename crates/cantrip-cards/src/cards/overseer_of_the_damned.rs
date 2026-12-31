use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a tapped 2/2 black Zombie creature token" (CR 111.1, 110.5b): it enters tapped, under the ability's controller.
fn create_a_tapped_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &tokens::ZOMBIE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::may_destroy_first_target,
            "When this creature enters, you may destroy target creature.",
        )
        .targets(&[targets::CREATURE]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::nontoken_creature_an_opponent_controls_dies),
            create_a_tapped_zombie,
            "Whenever a nontoken creature an opponent controls dies, create a tapped 2/2 black Zombie creature token.",
        ),
    ],
    ..oracle::OVERSEER_OF_THE_DAMNED
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];

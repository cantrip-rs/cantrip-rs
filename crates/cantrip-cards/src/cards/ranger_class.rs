use cantrip_api::*;
use cantrip_mechanics::targets::filters::creature;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{class, effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this Class enters, create a 2/2 green Wolf creature token."
fn wolf(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WOLF, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, wolf, "When this Class enters, create a 2/2 green Wolf creature token."),
        class::level_two("{1}{G}", "{1}{G}: Level 2"),
        triggered(
            triggers::YOU_ATTACK,
            effects::plus_one_counter_on_target,
            "Whenever you attack, put a +1/+1 counter on target attacking creature.",
        )
        .targets(&[targets::ATTACKING_CREATURE])
        .only_if(class::level_at_least::<2>),
        class::level_three("{3}{G}", "{3}{G}: Level 3"),
    ],
    play_rules: &[PlayRule::While(
        class::level_at_least::<3>,
        &[PlayRule::LookAtLibraryTop, PlayRule::LibraryTopSpells(creature, None)],
    )],
    ..oracle::RANGER_CLASS
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];

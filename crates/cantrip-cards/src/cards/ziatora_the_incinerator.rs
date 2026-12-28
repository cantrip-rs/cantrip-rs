use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "When you do, Ziatora deals damage equal to that creature's power to any target and you create three Treasure tokens" (CR 120.3,
/// 111.10a, 603.12): the damage is dealt by Ziatora, in the amount the reflexive ability carries (the sacrificed creature's power as it
/// last was on the battlefield, CR 608.2h), to the target chosen as it goes on the stack. The Treasures are created whether or not
/// the damage was dealt, and they go to Ziatora's controller.
fn damage_and_three_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, item.x as u32);
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, 3, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::may_sacrifice_another_creature_when_you_do_with_its_power,
        "At the beginning of your end step, you may sacrifice another creature. When you do, Ziatora deals damage equal to that creature's power to any target and you create three Treasure tokens.",
    )],
    delayed: &[delayed_trigger(
        damage_and_three_treasures,
        "When you do, Ziatora deals damage equal to that creature's power to any target and you create three Treasure tokens.",
    )
    .targets(&[targets::ANY])],
    ..oracle::ZIATORA_THE_INCINERATOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];

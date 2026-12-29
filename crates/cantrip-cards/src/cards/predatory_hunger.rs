use cantrip_api::*;
use cantrip_mechanics::{attach, targets, triggers};
use cantrip_oracle as oracle;

/// "An opponent" is this Aura's controller's opponent (CR 109.5), whoever controls the creature; a creature spell is one with
/// the type creature as it is cast (the ruling, 2008-04-01).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::opponent_casts_creature_spell),
        attach::plus_one_counter_on_enchanted_creature,
        "Whenever an opponent casts a creature spell, put a +1/+1 counter on enchanted creature.",
    )],
    ..oracle::PREDATORY_HUNGER
};

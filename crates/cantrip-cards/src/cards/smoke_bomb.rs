use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::all_creatures, statics::have_shroud, "All creatures have shroud.")],
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::sacrifice_this_when_you_do,
        "At the beginning of your upkeep, sacrifice this artifact. When you do, target creature you control can't be blocked this turn.",
    )],
    delayed: &[delayed_trigger(effects::target_creature_cant_be_blocked_this_turn, "When you do, target creature you control can't be blocked this turn.")
        .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::SMOKE_BOMB
};

use cantrip_api::*;
use cantrip_mechanics::{effects, mana, triggers};
use cantrip_oracle as oracle;

/// "This creature enters tapped." (CR 614.1d) and heroic: "Whenever you cast a spell that targets this creature, each opponent loses
/// 1 life. You gain life equal to the life lost this way." (CR 603.2, 601.2c, 119.3): what is gained is the total the opponents lost, so
/// two opponents make it 2.
fn each_opponent_loses_1_you_gain_life_lost(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_loses_life_you_gain_life_lost(g, item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        each_opponent_loses_1_you_gain_life_lost,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, each opponent loses 1 life. You gain life equal to the life lost this way.",
    )],
    ..oracle::TORMENTED_HERO
};

use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "If you control four or more creatures": the intervening "if" (CR 603.4).
fn four_or_more_creatures(q: &dyn Query, asker: &Asker) -> bool {
    creatures_you_control(q, asker.controller) >= 4
}

/// "At the beginning of your end step, create a 1/1 white and black Human Cleric creature token." (CR 111.4)
fn create_a_cleric(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WHITE_BLACK_HUMAN_CLERIC, 1)?;
    Ok(())
}

/// Westvale Cult Leader: "power and toughness are each equal to the number of creatures you control" (CR 604.3, 613.4a).
pub static BACK: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_creatures_you_control,
        "Westvale Cult Leader's power and toughness are each equal to the number of creatures you control.",
    )
    .lost_pt(0, 0)],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        create_a_cleric,
        "At the beginning of your end step, create a 1/1 white and black Human Cleric creature token.",
    )],
    ..oracle::WESTVALE_CULT_LEADER
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::transform_self,
        "At the beginning of your upkeep, if you control four or more creatures, transform this creature.",
    )
    .condition(four_or_more_creatures)],
    back: Some(&BACK),
    ..oracle::HANWEIR_MILITIA_CAPTAIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_BLACK_HUMAN_CLERIC];

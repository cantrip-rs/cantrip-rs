use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, create_a_token_then_attach_this, equip};
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a Food token, then create a 1/1 white Halfling creature token and attach this Equipment to it." (CR 111.1, 701.3a,
/// 608.2c): the Food first; nothing comes between the Halfling and the Pan attaching to it (the ruling). With more than one
/// creature token made, the Pan is attached to one of them, its controller's choice (the ruling).
fn food_then_a_halfling_wearing_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_a_food_token(g, item)?;
    g.end_sentence();
    create_a_token_then_attach_this(g, item, &tokens::HALFLING)
}

/// The granted "Whenever you gain life, this creature gets +X/+X until end of turn, where X is the amount of life you gained."
/// (CR 119.9, 611.2a): "you" is the creature's controller, and X the amount of that life gain event (`data[0]`).
fn gets_plus_that_much(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = item.data[0] as i32;
    cantrip_mechanics::pump(g, item.object, item.object, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            food_then_a_halfling_wearing_this,
            "When this Equipment enters, create a Food token, then create a 1/1 white Halfling creature token and attach this Equipment to it.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    delayed: &[triggered(
        triggers::YOU_GAIN_LIFE,
        gets_plus_that_much,
        "Whenever you gain life, this creature gets +X/+X until end of turn, where X is the amount of life you gained.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        statics::grant_delayed_ability,
        "Equipped creature has \"Whenever you gain life, this creature gets +X/+X until end of turn, where X is the amount of life you gained.\"",
    )],
    ..oracle::FIELD_TESTED_FRYING_PAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD, &tokens::HALFLING];

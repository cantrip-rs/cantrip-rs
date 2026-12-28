use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, targets, tokens::{self, FOOD, HALFLING}};
use cantrip_oracle as oracle;

/// I: "Put a +1/+1 counter on up to one target creature. Create a Food token." (CR 111.10b, 115.1): the Food is made by the Saga's
/// controller, and not at all when a creature was targeted and is no longer legal (CR 608.2b), the ability then not resolving.
fn counter_on_up_to_one_creature_and_food(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.add_counters(creature, CounterKind::PlusOne, 1);
    }
    tokens::create_a_food_token(g, item)
}

/// II: "Draw a card. Create a Food token." (CR 121.1, 111.10b): the draw and the Food, in that order.
fn draw_and_food(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    tokens::create_a_food_token(g, item)
}

/// III: "Create a 1/1 white Halfling creature token for each Food you control" (CR 111.1, 701.7): the Foods are counted once as the
/// ability resolves, and every Halfling is made at once, as one event, under the Saga's controller. Foods of an opponent do not count.
fn halfling_for_each_food_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let foods = permanents_with_subtype_you_control(g, item.controller, Subtype::Food) as u32;
    tokens::create(g, item.controller, &HALFLING, foods)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, counter_on_up_to_one_creature_and_food, "I \u{2014} Put a +1/+1 counter on up to one target creature. Create a Food token.")
            .targets(&[targets::CREATURE.optional()]),
        chapter(2, draw_and_food, "II \u{2014} Draw a card. Create a Food token."),
        chapter(3, halfling_for_each_food_you_control, "III \u{2014} Create a 1/1 white Halfling creature token for each Food you control."),
    ],
    ..oracle::OF_HERBS_AND_STEWED_RABBIT
};

pub static EXTRA: &[&CardDef] = &[&FOOD, &HALFLING];

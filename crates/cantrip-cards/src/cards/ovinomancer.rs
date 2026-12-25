use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "A 0/1 green Sheep creature token" (CR 111.1).
pub static SHEEP: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(1),
    ..token!(Sheep)
};

/// "Sacrifice it unless you return three basic lands you control to their owner's hand" (CR 118.12a, 205.4a): all three or none. The
/// cost itself takes only permanents the player controls.
fn sacrifice_this_unless_you_return_three_basic_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, Cost::return_to_hand(3, |q, _, id| lands::is_basic_land_card(q, id)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            sacrifice_this_unless_you_return_three_basic_lands,
            "When this creature enters, sacrifice it unless you return three basic lands you control to their owner's hand.",
        ),
        ability(
            TAP.and(RETURN_THIS),
            |g, item| effects::destroy_no_regen_and_its_controller_creates(g, item, &SHEEP),
            "{T}, Return this creature to its owner's hand: Destroy target creature. It can't be regenerated. That creature's controller creates a 0/1 green Sheep creature token.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::OVINOMANCER
};

pub static EXTRA: &[&CardDef] = &[&SHEEP];

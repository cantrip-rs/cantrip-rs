use cantrip_api::*;
use cantrip_mechanics::{effects, monarch, triggers::{THIS_ENTERS, YOUR_UPKEEP}};
use cantrip_oracle as oracle;

/// "Creatures you control can't be blocked this turn" (CR 509.1b, 611.2c): an effect on each creature you control as this resolves, none
/// that enters later. The same set of creatures `effects::creatures_you_control_gain` takes, with the CantBeBlocked effect in place of a keyword.
fn creatures_you_control_cant_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for id in creatures {
            g.add_effect(item.object, id, EffectKind::CantBeBlocked, Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::become_monarch, "When this creature enters, you become the monarch."),
        triggered(
            YOUR_UPKEEP,
            creatures_you_control_cant_be_blocked,
            "At the beginning of your upkeep, if you're the monarch, creatures you control can't be blocked this turn.",
        )
        .condition(monarch::you_are_the_monarch),
    ],
    ..oracle::KEEPER_OF_KEYS
};

use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_ENTERS, YOUR_UPKEEP};
use cantrip_mechanics::{effects, hand};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you may put a land card from your hand onto the battlefield. If you're the monarch, instead
/// you may put a creature or land card from your hand onto the battlefield." Which of the two is read as the ability resolves
/// (CR 608.2c), so the monarch is checked then, not when the trigger fires; the put is untapped and uses no land play.
fn may_put_a_land_or_creature_if_monarch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.state().player(item.controller).monarch {
        hand::may_put_onto_battlefield(g, item.controller, item.object, |c| c.is(CardType::Creature) || c.is(CardType::Land))?;
    } else {
        hand::may_put_onto_battlefield(g, item.controller, item.object, |c| c.is(CardType::Land))?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::become_monarch, "When this enchantment enters, you become the monarch."),
        triggered(
            YOUR_UPKEEP,
            may_put_a_land_or_creature_if_monarch,
            "At the beginning of your upkeep, you may put a land card from your hand onto the battlefield. If you're the monarch, instead you may put a creature or land card from your hand onto the battlefield.",
        ),
    ],
    ..oracle::COURT_OF_BOUNTY
};

use cantrip_api::*;
use cantrip_mechanics::statics::{have_haste, plus_pt};
use cantrip_mechanics::{history, lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("ReturnToHand", "pay {cost} to return {subject} to its owner's hand?", "", "Pay {cost}", "Leave it");

/// "You may pay 1 life. If you do, return this enchantment to its owner's hand." The life is paid as the ability
/// resolves, even if the enchantment has left, by a player with the life to pay (CR 119.4); it is returned only if it is
/// still on the battlefield.
fn pay_to_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, life(1), &ASK)? {
        g.return_to_hand(&[item.object]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_a_skeleton_pirate, "When this enchantment enters, create a 2/2 black Skeleton Pirate creature token."),
        triggered(
            triggers::YOUR_END_STEP,
            pay_to_return,
            "At the beginning of your end step, if you descended this turn, you may pay 1 life. If you do, return this enchantment to its owner's hand.",
        )
        .condition(history::descended_this_turn),
    ],
    statics: &[
        static_ability(Layer::PtModify, statics::your_of_subtype::<{ lands::sub(Subtype::Skeleton) }>, plus_pt::<1, 0>, "Skeletons you control get +1/+0 and have haste."),
        static_ability(Layer::Ability, statics::your_of_subtype::<{ lands::sub(Subtype::Skeleton) }>, have_haste, "Skeletons you control get +1/+0 and have haste."),
    ],
    ..oracle::CORPSES_OF_THE_LOST
};

pub static EXTRA: &[&CardDef] = &[&tokens::SKELETON_PIRATE];

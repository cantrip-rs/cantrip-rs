use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

static RETURN: Question =
    Question::new("ReturnToBattlefield", "pay {cost} to return {subject} from your graveyard to the battlefield?", "", "Pay {cost}", "Leave it");

/// "Whenever a Dragon you control dies while this card is in your graveyard, you may pay {1}{B}. If you do, return this card from
/// your graveyard to the battlefield." The trigger looks at the dying Dragon as it was on the battlefield (CR 603.10a), and this card
/// is asked only while it is still the object in the graveyard that triggered (CR 400.7), so its own death never triggers it.
fn pay_to_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_to_return_this_to_the_battlefield(g, item, cost("{1}{B}"), &RETURN, &[])
}

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Flying]),
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_dies::<{ lands::sub(Subtype::Dragon) }>),
        pay_to_return,
        "Whenever a Dragon you control dies while this card is in your graveyard, you may pay {1}{B}. If you do, return this card from your graveyard to the battlefield.",
    )
    // It returns this card from the graveyard, so it functions only there (CR 113.6m).
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::BONEYARD_SCOURGE
};

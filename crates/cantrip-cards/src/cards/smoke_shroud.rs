use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, lands, statics, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("ReturnAttached", "return it from your graveyard to the battlefield attached to that creature?", "", "Return it", "Leave it");

/// "You may return this card from your graveyard to the battlefield attached to that creature" (CR 303.4i, 400.7): the Aura
/// enters attached to the Ninja that entered, without targeting it. Nothing is asked where it can't (CR 608.2d): of a permanent it can't
/// enchant, one that has left the battlefield included, or once the card has left the graveyard.
fn return_attached(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(ninja) = item.subject.object() else { return Ok(()) };
    if g.could_enter_attached(item.object, item.controller, ninja) && effects::ask_may_this_card(g, item, Purpose::Ask(&ASK))? {
        g.put_onto_battlefield_attached(item.object, item.controller, ninja)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_enters::<{ lands::sub(Subtype::Ninja) }>),
        return_attached,
        "When a Ninja you control enters, you may return this card from your graveyard to the battlefield attached to that creature.",
    )
    // It returns this card from the graveyard, so it functions only there (CR 113.6m).
    .functions_in(IN_A_GRAVEYARD)],
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_flying, "Enchanted creature gets +1/+1 and has flying."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<1, 1>, "Enchanted creature gets +1/+1 and has flying.").continues(),
    ],
    ..oracle::SMOKE_SHROUD
};

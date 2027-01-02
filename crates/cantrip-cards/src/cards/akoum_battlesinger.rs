use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

static PUMP: Question = Question::new(
    "PumpAllies",
    "have Ally creatures you control get +1/+0 until end of turn?",
    "",
    "Get +1/+0",
    "Don't",
);

/// "You may have Ally creatures you control get +1/+0 until end of turn." (CR 608.2d, 611.2c): every creature its controller has
/// as the ability resolves that is an Ally, the type read through this card's words (CR 612.2).
fn may_pump_allies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&PUMP))? {
        let ally = g.words(item.object).subtype(Subtype::Ally);
        let you = item.controller;
        effects::pump_creatures_where(g, item.object, |g, id| g.controller(id) == you && g.chars(id).has_subtype(ally), 1, 0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Ally) }>),
        may_pump_allies,
        "Whenever this creature or another Ally you control enters, you may have Ally creatures you control get +1/+0 until end of turn.",
    )],
    ..oracle::AKOUM_BATTLESINGER
};
